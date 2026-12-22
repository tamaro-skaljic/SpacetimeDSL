//! How `#[spacetimedsl::dsl]` analyses a struct and generates its DSL methods.
//!
//! The module is private, so its items are `pub` without leaving the crate. A method of an
//! `api` type is the exception: it is callable wherever its type is, whichever module holds
//! the `impl` block, so a method only this crate calls stays `pub(crate)`.

use {
    crate::{
        api::dsl::{
            hook::{HookKind, Operation, Timing},
            table::{SingletonKind, SpacetimeDSLTableKind},
        },
        internal::dsl::{
            accessor::{self, AccessorArgument},
            after, before, delete, hook, insert, method, plural_accessor, plural_name, send,
            singleton,
            soft_delete::SoftDeleteMethodArgument,
            unique_index, update, with_default,
        },
    },
    proc_macro2::Span,
    spacetime_bindings_macro_input::{
        match_meta, sym,
        table::{IndexType, TableArgs},
        util::check_duplicate,
    },
    std::collections::BTreeMap,
    syn::{
        Ident, LitStr,
        ext::IdentExt,
        meta::{ParseNestedMeta, parser},
        parse::Parser,
        spanned::Spanned,
    },
};

pub mod attribute;

mod integration;

mod table;

mod column;

mod rust;

mod db;

pub mod dsl;

mod error;

mod spacetimedb;

pub fn try_parse(
    args: proc_macro2::TokenStream,
    input: &syn::DeriveInput,
) -> syn::Result<crate::api::Table> {
    let dsl_data = try_parse_dsl(&args)?;

    let (table_args, column_args) = integration::select_table_attribute(
        input,
        dsl_data.table_selector.as_ref(),
        dsl_data.kind.singleton().is_some(),
    )?;

    reject_unique_index_string_literals(&dsl_data.unique_index_string_literals, &table_args)?;

    if let SpacetimeDSLTableKind::Singleton(_) = dsl_data.kind {
        reject_unique_index_on_singleton(&dsl_data.unique_indices, &table_args)?;
    }

    reject_unknown_single_column_or_repeated_unique_indices(&dsl_data.unique_indices, &table_args)?;

    match &table_args.outbox {
        Some(outbox) => dsl::outbox::reject_what_an_outbox_cant_support(
            &dsl_data,
            outbox,
            &table_args.accessor.unraw(),
            &column_args,
        )?,
        None => dsl::outbox::reject_send_hooks(&dsl_data)?,
    }

    reject_hooks_without_their_methods(&dsl_data)?;

    table::try_parse(input, dsl_data, &table_args, &column_args)
}

/// Refuses a hook whose write the table doesn't perform. It runs after the refusals of an outbox,
/// which refuse every hook but the send hooks, so that an outbox's hook of another write gets the
/// outbox's refusal rather than one that asks to enable its method.
fn reject_hooks_without_their_methods(dsl_data: &DSLData) -> syn::Result<()> {
    let declared_hook_span = |kind| dsl_data.declared_hook_spans.get(&kind).copied();

    if !dsl_data.update_method.unwrap_or(true) {
        if let Some(span) = declared_hook_span(HookKind::BEFORE_UPDATE) {
            return Err(error::before_update_hook_without_update_method(span));
        }
        if let Some(span) = declared_hook_span(HookKind::AFTER_UPDATE) {
            return Err(error::after_update_hook_without_update_method(span));
        }
    }

    if !dsl_data.delete_method.unwrap_or(true) {
        if let Some(span) = declared_hook_span(HookKind::BEFORE_DELETE) {
            return Err(error::before_delete_hook_without_delete_method(span));
        }

        if let Some(span) = declared_hook_span(HookKind::AFTER_DELETE) {
            return Err(error::after_delete_hook_without_delete_method(span));
        }
    }

    if !dsl_data
        .soft_delete_method
        .as_ref()
        .is_some_and(SoftDeleteMethodArgument::is_enabled)
    {
        if let Some(span) = declared_hook_span(HookKind::BEFORE_SOFT_DELETE) {
            return Err(error::before_soft_delete_hook_on_table_not_soft_deletable(
                span,
            ));
        }

        if let Some(span) = declared_hook_span(HookKind::AFTER_SOFT_DELETE) {
            return Err(error::after_soft_delete_hook_on_table_not_soft_deletable(
                span,
            ));
        }
    }

    Ok(())
}

/// `unique_index(accessor = "...")` gives a string where `unique_index` takes an index's
/// accessor. Its refusal names the accessor to write where the string is an index's canonical
/// name or its accessor, and the accessors of the table's indices otherwise.
fn reject_unique_index_string_literals(
    string_literals: &[LitStr],
    table_args: &TableArgs,
) -> syn::Result<()> {
    let Some(literal) = string_literals.first() else {
        return Ok(());
    };

    let value = literal.value();

    let named_index = table_args.indices.iter().find(|index| {
        index.accessor == value
            || index
                .canonical_name
                .as_ref()
                .is_some_and(|canonical_name| canonical_name.value() == value)
    });

    let multi_column_indices = multi_column_index_accessors(table_args);

    let target = match named_index {
        Some(index) => match single_column_of(&index.kind) {
            None => StringLiteralTarget::IndexOverSeveralColumns {
                accessor: &index.accessor,
            },
            Some(column) => match index.is_unique {
                true => StringLiteralTarget::UniqueIndexOverOneColumn {
                    accessor: &index.accessor,
                    column,
                },
                false => StringLiteralTarget::IndexOverOneColumn {
                    accessor: &index.accessor,
                    column,
                },
            },
        },
        None => StringLiteralTarget::NoIndex {
            multi_column_indices: &multi_column_indices,
        },
    };

    Err(error::unique_index_with_string_literal(literal, target))
}

/// What the string of `unique_index(accessor = "...")` names, by an index's accessor or its
/// canonical name, which decides the fix its refusal gives.
pub enum StringLiteralTarget<'a> {
    /// An index over several columns, whose accessor to write.
    IndexOverSeveralColumns { accessor: &'a Ident },

    /// An index over one column which isn't unique.
    IndexOverOneColumn {
        accessor: &'a Ident,

        column: &'a Ident,
    },

    /// An index over one column which `#[unique]` or `#[primary_key]` makes unique already.
    UniqueIndexOverOneColumn {
        accessor: &'a Ident,

        column: &'a Ident,
    },

    /// No index, with the accessors of the indices over several columns, which `unique_index`
    /// takes.
    NoIndex {
        multi_column_indices: &'a [&'a Ident],
    },
}

/// The accessors of the table's indices over several columns, the only ones `unique_index`
/// takes.
fn multi_column_index_accessors(table_args: &TableArgs) -> Vec<&Ident> {
    table_args
        .indices
        .iter()
        .filter(|index| single_column_of(&index.kind).is_none())
        .map(|index| &index.accessor)
        .collect()
}

/// A singleton holds exactly one row, so a declared unique index would be a second way to
/// fetch it.
///
/// When the index it names is declared in `#[table]`, the message names that index as
/// well: removing only `unique_index` would leave a multi-column index, which
/// `SpacetimeDBTable::map` rejects next.
fn reject_unique_index_on_singleton(
    unique_indices: &[AccessorArgument],
    table_args: &TableArgs,
) -> syn::Result<()> {
    let Some(unique_index_argument) = unique_indices.first() else {
        return Ok(());
    };

    let names_a_declared_index = table_args
        .indices
        .iter()
        .any(|index| index.accessor == unique_index_argument.accessor);

    Err(error::unique_index_on_singleton(
        unique_index_argument,
        names_a_declared_index,
    ))
}

/// `unique_index(accessor = …)` makes an index over several columns declared in `#[table]`
/// unique, so it has to name one of those, and each only once. **SpacetimeDB** makes an
/// index over one column unique itself, through `#[unique]` on that column.
fn reject_unknown_single_column_or_repeated_unique_indices(
    unique_indices: &[AccessorArgument],
    table_args: &TableArgs,
) -> syn::Result<()> {
    for (position, unique_index_argument) in unique_indices.iter().enumerate() {
        let Some(index) = table_args
            .indices
            .iter()
            .find(|index| index.accessor == unique_index_argument.accessor)
        else {
            return Err(error::unknown_unique_index(
                &unique_index_argument.accessor,
                &multi_column_index_accessors(table_args),
            ));
        };

        if let Some(column) = single_column_of(&index.kind) {
            return Err(match index.is_unique {
                true => {
                    error::unique_index_on_unique_single_column_index(unique_index_argument, column)
                }
                false => error::unique_index_on_single_column_index(unique_index_argument, column),
            });
        }

        if unique_indices[..position]
            .iter()
            .any(|earlier| earlier.accessor == unique_index_argument.accessor)
        {
            return Err(error::repeated_unique_index(unique_index_argument));
        }
    }

    Ok(())
}

/// The column of an index over one column, `None` for an index over several.
///
/// `spacetime-bindings-macro-input` has the same function, `IndexArg::single_column`, which it
/// keeps private, so this one goes once a release of that crate makes it public.
fn single_column_of(kind: &IndexType) -> Option<&Ident> {
    match kind {
        IndexType::BTree { columns } | IndexType::Hash { columns } => match columns.as_slice() {
            [column] => Some(column),
            _ => None,
        },
        IndexType::Direct { column } => Some(column),
    }
}

fn try_parse_dsl(args: &proc_macro2::TokenStream) -> syn::Result<DSLData> {
    validate(parse_dsl_arguments(args)?, args)
}

/// Every `#[dsl(...)]` argument as written, with the spans the diagnostics point at.
struct ParsedDSLArguments {
    singleton: Option<Span>,
    singleton_with_default: Option<Span>,
    plural_accessor: Option<AccessorArgument>,
    table_selector: Option<Ident>,
    unique_indices: Vec<AccessorArgument>,
    unique_index_string_literals: Vec<LitStr>,
    declared_hook_spans: BTreeMap<HookKind, Span>,
    update_method: Option<bool>,
    delete_method: Option<bool>,
    soft_delete_method: Option<SoftDeleteMethodArgument>,
    method: Option<Span>,
}

/// Parses every `#[dsl(...)]` argument. It rejects only what cannot be parsed: an unknown
/// or repeated argument, an argument given in both its forms, or a value of the wrong kind.
/// How the arguments combine is left to [`validate`].
fn parse_dsl_arguments(args: &proc_macro2::TokenStream) -> syn::Result<ParsedDSLArguments> {
    let mut plural_accessor_argument: Option<AccessorArgument> = None;
    let mut plural_name_argument: Option<AccessorArgument> = None;
    let mut table_selector: Option<Ident> = None;
    let mut singleton_span: Option<Span> = None;
    let mut singleton_with_default: Option<Span> = None;

    let mut unique_indices = vec![];
    let mut unique_index_string_literals = vec![];

    let mut hooks = None;
    let mut before_hooks = None;
    let mut after_hooks = None;
    let mut declared_hook_spans = BTreeMap::new();

    let mut method_span: Option<Span> = None;
    let mut update_method = None;
    let mut delete_method = None;
    let mut soft_delete_method: Option<SoftDeleteMethodArgument> = None;

    parser(|meta| {
        // Apart from `match_meta!`, whose refusal of an unknown argument lists the arguments
        // it matches, so that the list leaves the deprecated form out.
        if meta.path == plural_name {
            check_duplicate(&plural_name_argument, &meta)?;
            plural_name_argument = Some(AccessorArgument::try_parse_deprecated(
                &meta,
                &plural_accessor,
            )?);
            return Ok(());
        }

        match_meta!(match meta {
            singleton => {
                check_duplicate(&singleton_span, &meta)?;

                singleton_span = Some(meta.path.span());

                // `#[dsl(singleton)]` carries no list, `#[dsl(singleton(with_default))]` does.
                if meta.input.peek(syn::token::Paren) {
                    meta.parse_nested_meta(|meta| {
                        match_meta!(match meta {
                            with_default => {
                                check_duplicate(&singleton_with_default, &meta)?;
                                singleton_with_default = Some(meta.path.span());
                            }
                        });
                        Ok(())
                    })?;
                }
            }
            plural_accessor => {
                check_duplicate(&plural_accessor_argument, &meta)?;
                plural_accessor_argument = Some(AccessorArgument::try_parse(&meta)?);
            }
            dsl::table => {
                check_duplicate(&table_selector, &meta)?;
                table_selector = Some(meta.value()?.parse()?);
            }
            unique_index => match try_parse_unique_index(meta)? {
                ParsedUniqueIndex::Accessor(argument) => unique_indices.push(argument),
                ParsedUniqueIndex::StringLiteral(literal) => {
                    unique_index_string_literals.push(literal)
                }
            },
            hook => {
                check_duplicate(&hooks, &meta)?;
                hooks = Some(());

                meta.parse_nested_meta(|meta| {
                    match_meta!(match meta {
                        before => {
                            check_duplicate(&before_hooks, &meta)?;
                            before_hooks = Some(());
                            parse_hooks_of_timing(meta, Timing::Before, &mut declared_hook_spans)?;
                        }
                        after => {
                            check_duplicate(&after_hooks, &meta)?;
                            after_hooks = Some(());
                            parse_hooks_of_timing(meta, Timing::After, &mut declared_hook_spans)?;
                        }
                    });
                    Ok(())
                })?;
            }
            method => {
                check_duplicate(&method_span, &meta)?;

                method_span = Some(meta.path.span());

                use dsl::soft_delete;

                meta.parse_nested_meta(|meta| {
                    match_meta!(match meta {
                        update => {
                            check_duplicate(&update_method, &meta)?;
                            update_method = Some(meta.value()?.parse::<syn::LitBool>()?.value);
                        }
                        delete => {
                            check_duplicate(&delete_method, &meta)?;
                            delete_method = Some(meta.value()?.parse::<syn::LitBool>()?.value);
                        }
                        soft_delete => {
                            check_duplicate(&soft_delete_method, &meta)?;
                            let path = meta.path.clone();
                            let value = meta.value()?.parse::<syn::LitBool>()?;
                            soft_delete_method = Some(SoftDeleteMethodArgument { path, value });
                        }
                    });
                    Ok(())
                })?;
            }
        });
        Ok(())
    })
    .parse2(args.clone())?;

    Ok(ParsedDSLArguments {
        singleton: singleton_span,
        singleton_with_default,
        plural_accessor: accessor::try_to_take_either(
            plural_accessor_argument,
            plural_name_argument,
        )?,
        table_selector,
        unique_indices,
        unique_index_string_literals,
        declared_hook_spans,
        update_method,
        delete_method,
        soft_delete_method,
        method: method_span,
    })
}

/// Parses the operations of `before(...)` or `after(...)` into `declared_hook_spans`.
fn parse_hooks_of_timing(
    meta: ParseNestedMeta<'_>,
    timing: Timing,
    declared_hook_spans: &mut BTreeMap<HookKind, Span>,
) -> syn::Result<()> {
    meta.parse_nested_meta(|meta| {
        use dsl::soft_delete;
        let operation = match_meta!(match meta {
            insert => Operation::Insert,
            send => Operation::Send,
            update => Operation::Update,
            delete => Operation::Delete,
            soft_delete => Operation::SoftDelete,
        });
        let kind = HookKind { timing, operation };

        check_duplicate(&declared_hook_spans.get(&kind), &meta)?;
        declared_hook_spans.insert(kind, meta.path.span());

        Ok(())
    })
}

/// Checks how the parsed arguments combine. The checks run in a fixed order, which decides
/// the diagnostic an input breaking several rules gets.
fn validate(parsed: ParsedDSLArguments, args: &proc_macro2::TokenStream) -> syn::Result<DSLData> {
    let ParsedDSLArguments {
        singleton: singleton_span,
        singleton_with_default,
        plural_accessor: plural_accessor_argument,
        table_selector,
        unique_indices,
        unique_index_string_literals,
        declared_hook_spans,
        update_method,
        delete_method,
        soft_delete_method,
        method: method_span,
    } = parsed;

    let is_singleton = singleton_span.is_some();

    if let Some(soft_delete_method) = &soft_delete_method
        && delete_method.is_none()
    {
        return Err(error::soft_delete_method_without_delete_method(
            &soft_delete_method.path,
        ));
    }

    if let Some(span) = singleton_with_default
        && update_method == Some(false)
    {
        return Err(error::update_method_disabled_on_singleton_with_default(
            span,
        ));
    }

    if is_singleton && let Some(plural_accessor_argument) = &plural_accessor_argument {
        return Err(error::plural_accessor_on_singleton(
            plural_accessor_argument,
        ));
    }

    let deprecation_warnings =
        accessor::deprecation_warnings(plural_accessor_argument.iter().chain(&unique_indices));

    let kind = if is_singleton {
        SpacetimeDSLTableKind::Singleton(match singleton_with_default {
            None => SingletonKind::WithoutDefault,
            Some(_) => SingletonKind::WithDefault,
        })
    } else {
        SpacetimeDSLTableKind::Normal {
            plural_accessor: plural_accessor_argument
                .ok_or_else(|| error::missing_plural_accessor(args))?
                .accessor,
        }
    };

    Ok(DSLData {
        kind,
        table_selector,
        unique_indices,
        unique_index_string_literals,
        declared_hook_spans,
        update_method,
        delete_method,
        soft_delete_method,
        singleton_span,
        method_span,
        deprecation_warnings,
    })
}

pub struct DSLData {
    kind: SpacetimeDSLTableKind,

    /// `table = <accessor>`: the `#[table]` attribute this `#[dsl]` belongs to.
    table_selector: Option<Ident>,

    unique_indices: Vec<AccessorArgument>,

    /// `unique_index(accessor = "...")`: strings, which `try_parse` refuses once it knows the
    /// table's indices.
    unique_index_string_literals: Vec<LitStr>,

    /// Every declared hook, with the span the diagnostics point at.
    declared_hook_spans: BTreeMap<HookKind, Span>,

    update_method: Option<bool>,

    delete_method: Option<bool>,

    soft_delete_method: Option<SoftDeleteMethodArgument>,

    /// The span of `singleton`, which an outbox refuses.
    singleton_span: Option<Span>,

    /// The span of `method`, where an outbox's refusal of its methods points.
    method_span: Option<Span>,

    deprecation_warnings: proc_macro2::TokenStream,
}

/// Parses `unique_index(accessor = ...)`, or its deprecated form `unique_index(name = ...)`.
fn try_parse_unique_index(meta: ParseNestedMeta<'_>) -> syn::Result<ParsedUniqueIndex> {
    let mut accessor_argument: Option<AccessorArgument> = None;
    let mut name_argument: Option<AccessorArgument> = None;
    let mut string_literal: Option<LitStr> = None;

    // `ParseNestedMeta::parse_nested_meta` refuses an empty list without naming the accessor
    // it lacks, so an empty list is only consumed, and gets the refusal below.
    if is_an_empty_list(&meta)? {
        let _empty_list;
        syn::parenthesized!(_empty_list in meta.input);
    } else {
        meta.parse_nested_meta(|meta| {
            // Apart from `match_meta!`, for the reason `parse_dsl_arguments` gives.
            if meta.path == sym::name {
                check_duplicate(&name_argument, &meta)?;

                match try_parse_string_literal(&meta)? {
                    Some(literal) => string_literal = Some(literal),
                    None => {
                        name_argument = Some(AccessorArgument::try_parse_deprecated(
                            &meta,
                            &sym::accessor,
                        )?)
                    }
                }

                return Ok(());
            }

            match_meta!(match meta {
                sym::accessor => {
                    check_duplicate(&accessor_argument, &meta)?;

                    match try_parse_string_literal(&meta)? {
                        Some(literal) => string_literal = Some(literal),
                        None => accessor_argument = Some(AccessorArgument::try_parse(&meta)?),
                    }
                }
            });
            Ok(())
        })?;
    }

    if let Some(literal) = string_literal {
        return Ok(ParsedUniqueIndex::StringLiteral(literal));
    }

    accessor::try_to_take_either(accessor_argument, name_argument)?
        .map(ParsedUniqueIndex::Accessor)
        .ok_or_else(|| error::missing_unique_index_accessor(&meta))
}

/// What `unique_index(...)` gives: an index's accessor, or a string, such as its canonical
/// name, which `try_parse` refuses once it knows the table's indices, so that the refusal can
/// name the accessor to write.
enum ParsedUniqueIndex {
    Accessor(AccessorArgument),
    StringLiteral(LitStr),
}

/// The string that `meta` gives as its value, or `None` for any other value.
fn try_parse_string_literal(meta: &ParseNestedMeta<'_>) -> syn::Result<Option<LitStr>> {
    if !(meta.input.peek(syn::Token![=]) && meta.input.peek2(LitStr)) {
        return Ok(None);
    }

    Ok(Some(meta.value()?.parse()?))
}

/// Whether the list that `meta` holds is `()`, looked at without consuming it.
fn is_an_empty_list(meta: &ParseNestedMeta<'_>) -> syn::Result<bool> {
    let list = meta.input.fork();

    let content;
    syn::parenthesized!(content in list);

    Ok(content.is_empty())
}
