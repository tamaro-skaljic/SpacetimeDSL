//! Every diagnostic SpacetimeDSL reports for a table it rejects.
//!
//! Each rejection is written here exactly once, so the wording users read is reviewed in
//! one place rather than scattered through the parsers that detect it. The caller decides
//! whether the input is rejected and which tokens the diagnostic underlines; these
//! functions only build the message around what they are given.
//!
//! The `compile-tests` pin every message together with the span it underlines.

use {
    crate::{
        api::dsl::{
            hook::{HookKind, Timing},
            reference::ReferencingTable,
            soft_delete::SoftDeleteMarkerKind,
            table::SingletonKind,
        },
        internal::{
            StringLiteralTarget,
            dsl::{
                accessor::AccessorArgument,
                column_role,
                hook::{operation_word, timing_word},
            },
        },
    },
    proc_macro2::Span,
    quote::ToTokens,
    syn::{Error, Ident, LitStr, Path, Type, Visibility, meta::ParseNestedMeta},
};

/// Why a singleton is never soft-deletable, shared by the three shapes it is rejected in.
const SINGLETON_IS_NEVER_SOFT_DELETABLE: &str = "A singleton holds one row which the DSL looks up by its injected primary key, so retiring that row would leave the table with a row no method can reach.";

/// A visibility the way the user wrote it: `` `pub` ``, `` `pub(crate)` ``,
/// `` `pub(in path)` ``, or "no visibility modifier" for a private field.
fn written_path(path: &Path) -> String {
    path.to_token_stream().to_string().replace(' ', "")
}

fn written_visibility(visibility: &Visibility) -> String {
    match visibility {
        Visibility::Public(_) => "`pub`".to_string(),
        Visibility::Restricted(restricted) => {
            let path = restricted
                .path
                .to_token_stream()
                .to_string()
                .replace(' ', "");

            match restricted.in_token {
                Some(_) => format!("`pub(in {path})`"),
                None => format!("`pub({path})`"),
            }
        }
        Visibility::Inherited => "no visibility modifier".to_string(),
    }
}

// Column types

pub fn unsupported_column_type(column_type: &Type) -> Error {
    let kind = match column_type {
        Type::Array(_) => "an array",
        Type::Tuple(_) => "a tuple",
        Type::Reference(_) => "a reference",
        Type::Slice(_) => "a slice",
        Type::FnPtr(_) => "a function pointer",
        Type::TraitObject(_) => "a trait object",
        Type::ImplTrait(_) => "an `impl Trait`",
        Type::Never(_) => "the never type",
        Type::Path(_) => "a qualified path such as `<T as Trait>::Type`",
        Type::Ptr(_) => "a raw pointer",
        Type::Infer(_) => "the inferred type `_`",
        Type::Macro(_) => "a macro",
        _ => "not a path",
    };

    Error::new_spanned(
        column_type,
        format!(
            "SpacetimeDSL supports only path types as column types, such as `u64`, `String` or `spacetimedb::Timestamp`! This column's type is {kind}."
        ),
    )
}

// `#[table]`

pub fn missing_table_attribute(struct_name: &Ident) -> Error {
    Error::new_spanned(
        struct_name,
        "Haven't found a `#[table]`/`#[spacetimedb::table]` attribute below this `#[dsl]`! `#[dsl]`/`#[spacetimedsl::dsl]` builds on the table it declares, so write it above that `#[table]`.",
    )
}

/// A rule the generator relies on which does not hold: a bug of SpacetimeDSL, not of the table.
pub fn generator_bug(struct_name: &Ident, broken_rule: &str) -> Error {
    Error::new_spanned(
        struct_name,
        format!(
            "SpacetimeDSL broke its own rule that {broken_rule}! This is a bug of SpacetimeDSL: please report it at https://github.com/tamaro-skaljic/SpacetimeDSL/issues."
        ),
    )
}

pub fn struct_named_like_its_table_type(struct_name: &Ident, table_accessor: &Ident) -> Error {
    Error::new_spanned(
        struct_name,
        format!(
            "`#[dsl]` generates the type `{struct_name}` for the `{table_accessor}` table, so the struct cannot be called `{struct_name}` as well! Rename the struct, or change `accessor = {table_accessor}` in its `#[table]`."
        ),
    )
}

pub fn table_selector_missing(struct_name: &Ident, accessors: &[&Ident]) -> Error {
    Error::new_spanned(
        struct_name,
        format!(
            "There are {} `#[table]` attributes below this `#[dsl]` ({}), so it has to name the one it belongs to! Add `table = <accessor>`, such as `#[dsl(table = {}, ...)]`.",
            accessors.len(),
            quoted_list(accessors),
            accessors[0],
        ),
    )
}

pub fn table_selector_names_no_table(table_selector: &Ident, accessors: &[&Ident]) -> Error {
    Error::new_spanned(
        table_selector,
        format!(
            "No `#[table]` attribute below this `#[dsl]` has the accessor `{table_selector}`! Found: {}. A `#[dsl]` sees only the `#[table]` attributes below it.",
            quoted_list(accessors),
        ),
    )
}

fn quoted_list(idents: &[&Ident]) -> String {
    idents
        .iter()
        .map(|ident| format!("`{ident}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn singleton_without_exactly_one_table_attribute(
    struct_name: &Ident,
    count_of_table_attributes: usize,
) -> Error {
    Error::new_spanned(
        struct_name,
        format!(
            "Singleton tables must have exactly one `#[table]` attribute, but found {count_of_table_attributes}!"
        ),
    )
}

pub fn multi_column_index_on_singleton(index_name: &Ident, column_names: &[Ident]) -> Error {
    Error::new_spanned(
        index_name,
        format!(
            "Multi-column indices are not allowed on singleton tables! Found index `{}` on columns `{}`.",
            index_name,
            column_names
                .iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(", "),
        ),
    )
}

// `#[dsl(plural_accessor)]` and `#[dsl(unique_index)]`
//
// A message that asks for a key names its documented form; a message about a key the
// declaration writes names it the way the declaration does, which may be its deprecated form.

/// Underlines the deprecated one, which is what to remove.
pub fn accessor_given_in_both_forms(
    accessor: &AccessorArgument,
    deprecated_name: &AccessorArgument,
) -> Error {
    Error::new_spanned(
        deprecated_name,
        format!(
            "`{}` and its deprecated form `{}` are both given! Remove `{deprecated_name}`.",
            accessor.key, deprecated_name.key,
        ),
    )
}

pub fn missing_plural_accessor(dsl_arguments: &impl ToTokens) -> Error {
    Error::new_spanned(
        dsl_arguments,
        "PluralAccessor must be set in `#[dsl(plural_accessor = PluralAccessor)]`",
    )
}

pub fn plural_accessor_on_singleton(plural_accessor: &AccessorArgument) -> Error {
    let key = &plural_accessor.key;

    Error::new_spanned(
        &plural_accessor.accessor,
        format!(
            "`{key}` is not allowed on singleton tables! Use `#[dsl(singleton)]` without `{key}`."
        ),
    )
}

/// Built by [`ParseNestedMeta::error`], which underlines `unique_index` together with its
/// arguments.
pub fn missing_unique_index_accessor(meta: &ParseNestedMeta<'_>) -> Error {
    meta.error(
        "IndexAccessor must be set in `#[dsl(unique_index(accessor = IndexAccessor))]`, e.g. `accessor = my_index`.",
    )
}

pub fn unique_index_on_singleton(
    unique_index: &AccessorArgument,
    names_a_declared_index: bool,
) -> Error {
    let accessor = &unique_index.accessor;

    let removal = match names_a_declared_index {
        true => format!(
            "Remove `unique_index({unique_index})` and the `{accessor}` index from `#[table]`."
        ),
        false => format!("Remove `unique_index({unique_index})`."),
    };

    Error::new_spanned(
        accessor,
        format!("`unique_index` is not allowed on singleton tables! {removal}"),
    )
}

/// The accessors `unique_index` takes, listed: those of the indices over several columns.
fn quoted_list_or_none(multi_column_indices: &[&Ident]) -> String {
    match multi_column_indices.is_empty() {
        true => "none".to_string(),
        false => quoted_list(multi_column_indices),
    }
}

pub fn unknown_unique_index(
    unique_index_accessor: &Ident,
    multi_column_indices: &[&Ident],
) -> Error {
    Error::new_spanned(
        unique_index_accessor,
        format!(
            "No index of this table has the accessor `{unique_index_accessor}`! Its indices over several columns: {}.",
            quoted_list_or_none(multi_column_indices)
        ),
    )
}

pub fn unique_index_with_string_literal(
    literal: &LitStr,
    target: StringLiteralTarget<'_>,
) -> Error {
    let fix = match target {
        StringLiteralTarget::IndexOverSeveralColumns { accessor } => {
            format!("Write `unique_index(accessor = {accessor})`.")
        }
        StringLiteralTarget::IndexOverOneColumn { accessor, column } => format!(
            "The string names `{accessor}`, an index over the one column `{column}`, which `unique_index` doesn't make unique: put `#[unique]` on `{column}`, which makes `{accessor}` unique, and remove this `unique_index`."
        ),
        StringLiteralTarget::UniqueIndexOverOneColumn { accessor, column } => format!(
            "The string names `{accessor}`, an index over the one column `{column}`, which is unique already: remove this `unique_index`."
        ),
        StringLiteralTarget::NoIndex {
            multi_column_indices,
        } => format!(
            "The accessors of this table's indices over several columns: {}.",
            quoted_list_or_none(multi_column_indices)
        ),
    };

    Error::new_spanned(
        literal,
        format!(
            "`unique_index` takes the accessor of an index as an identifier, not a string such as its canonical name! {fix}"
        ),
    )
}

pub fn unique_index_on_single_column_index(
    unique_index: &AccessorArgument,
    column: &Ident,
) -> Error {
    let accessor = &unique_index.accessor;

    Error::new_spanned(
        accessor,
        format!(
            "`{accessor}` is an index over the one column `{column}`, which `unique_index` doesn't make unique! Put `#[unique]` on `{column}`, which makes `{accessor}` unique, and remove `unique_index({unique_index})`."
        ),
    )
}

pub fn unique_index_on_unique_single_column_index(
    unique_index: &AccessorArgument,
    column: &Ident,
) -> Error {
    let accessor = &unique_index.accessor;

    Error::new_spanned(
        accessor,
        format!(
            "`{accessor}` is an index over the one column `{column}`, which is unique already! Remove `unique_index({unique_index})`."
        ),
    )
}

pub fn repeated_unique_index(unique_index: &AccessorArgument) -> Error {
    Error::new_spanned(
        &unique_index.accessor,
        format!(
            "`unique_index({unique_index})` is given twice! Remove this one, or name another index."
        ),
    )
}

// `#[dsl(method(..))]`

pub fn missing_update_method_with_non_private_column(struct_name: &Ident) -> Error {
    Error::new_spanned(
        struct_name,
        "HasUpdateMethod must be set in `#[dsl(method(update = HasUpdateMethod))]`\nBecause you have at least one column which is not private, you should set `#[dsl(method(update = true))]`.\nIf, instead, you want immutable rows in this table which don't have setters and can't be updated, all columns must be private and you must specify `#[dsl(method(update = false))]`.",
    )
}

pub fn missing_update_method_with_only_private_columns(struct_name: &Ident) -> Error {
    Error::new_spanned(
        struct_name,
        format!(
            "HasUpdateMethod must be set in `#[dsl(method(update = HasUpdateMethod))]`, e.g. `update = false`.\nBecause all your columns are private, you should set `#[dsl(method(update = false))]`.\nIf, instead, you want mutable rows in this table which have setters and can be updated, at least one column must be non-private, carry `#[set_on_update]` or be named {}, and you must specify `#[dsl(method(update = true))]`.",
            column_role::slash_separated(&column_role::SET_ON_UPDATE_COLUMN_NAMES),
        ),
    )
}

pub fn non_private_column_without_update_method(visibility: &Visibility) -> Error {
    Error::new_spanned(
        visibility,
        format!(
            "All columns in a table with disabled `update` DSL method should be private! Found: {}",
            written_visibility(visibility)
        ),
    )
}

pub fn update_method_disabled_with_set_on_update_column(struct_name: &Ident) -> Error {
    let set_on_update_column_names =
        column_role::slash_separated(&column_role::SET_ON_UPDATE_COLUMN_NAMES);

    Error::new_spanned(
        struct_name,
        format!(
            "Because you have a column named {set_on_update_column_names}, you must specify `#[dsl(method(update = true))]`\nIf, instead, you want immutable rows in this table which don't have setters and can't be updated, all columns must be private, you must remove the {set_on_update_column_names} column and you must specify `#[dsl(method(update = false))]`."
        ),
    )
}

pub fn update_method_disabled_on_singleton_with_default(with_default: Span) -> Error {
    Error::new(
        with_default,
        "Cannot disable the `update` method with `#[dsl(method(update = false))]` on a table with `#[dsl(singleton(with_default))]`!\n`upsert_<table>` is the only method which writes the row of such a table, so the table could never hold one.",
    )
}

pub fn soft_delete_method_without_delete_method(soft_delete_method_path: &impl ToTokens) -> Error {
    Error::new_spanned(
        soft_delete_method_path,
        "`#[dsl(method(soft_delete = ...))]` requires `#[dsl(method(delete = ...))]` to be set as well, e.g. `method(delete = true, soft_delete = true)`.\nSoft deletion retires a row instead of removing it, which only says something next to a decision about whether the table removes rows at all.",
    )
}

// `#[dsl(hook(..))]`

pub fn before_update_hook_without_update_method(hook: Span) -> Error {
    Error::new(
        hook,
        "Cannot have a `before_update` hook when the `update` method is disabled with `#[dsl(method(update = false))]`",
    )
}

pub fn after_update_hook_without_update_method(hook: Span) -> Error {
    Error::new(
        hook,
        "Cannot have an `after_update` hook when the `update` method is disabled with `#[dsl(method(update = false))]`",
    )
}

pub fn before_delete_hook_without_delete_method(hook: Span) -> Error {
    Error::new(
        hook,
        "Cannot have a `before_delete` hook when the `delete` method is disabled with `#[dsl(method(delete = false))]`",
    )
}

pub fn after_delete_hook_without_delete_method(hook: Span) -> Error {
    Error::new(
        hook,
        "Cannot have an `after_delete` hook when the `delete` method is disabled with `#[dsl(method(delete = false))]`",
    )
}

pub fn before_soft_delete_hook_on_table_not_soft_deletable(hook: Span) -> Error {
    Error::new(
        hook,
        "Cannot have a `before_soft_delete` hook when the table is not soft-deletable. Enable it with `#[dsl(method(soft_delete = true))]`",
    )
}

pub fn after_soft_delete_hook_on_table_not_soft_deletable(hook: Span) -> Error {
    Error::new(
        hook,
        "Cannot have an `after_soft_delete` hook when the table is not soft-deletable. Enable it with `#[dsl(method(soft_delete = true))]`",
    )
}

pub fn send_hook_on_table_that_is_not_an_outbox(hook: Span, timing: Timing) -> Error {
    let timing = timing_word(timing);

    Error::new(
        hook,
        format!(
            "Only an outbox has a `{timing}_send` hook, since only its insert sends: write `{timing}(insert)`, or make the table an outbox with `outbox(...)` on `#[spacetimedb::table]`"
        ),
    )
}

// An outbox

pub fn singleton_outbox(singleton: Span, table_accessor: &Ident) -> Error {
    Error::new(
        singleton,
        format!(
            "The `{table_accessor}` table is an outbox, whose rows are messages that SpacetimeDB sends, so it can't be a singleton: remove `singleton`, and write a `plural_accessor`"
        ),
    )
}

pub fn outbox_with_methods_beyond_insert(span: Span, table_accessor: &Ident) -> Error {
    Error::new(
        span,
        format!(
            "The `{table_accessor}` table is an outbox, whose rows are only inserted, through `send_{table_accessor}`: write `#[dsl(method(update = false, delete = false))]`"
        ),
    )
}

pub fn soft_deletable_outbox(
    soft_delete_method_path: &impl ToTokens,
    table_accessor: &Ident,
) -> Error {
    Error::new_spanned(
        soft_delete_method_path,
        format!(
            "The `{table_accessor}` table is an outbox, whose rows are only inserted, through `send_{table_accessor}`, so it can't be soft-deletable: remove `soft_delete` from `#[dsl(method(...))]`"
        ),
    )
}

pub fn foreign_key_on_outbox(
    foreign_key_attribute: &impl ToTokens,
    table_accessor: &Ident,
    referenced_table_accessor: &Ident,
    referenced_table_path: &Path,
) -> Error {
    let referenced_table_path = written_path(referenced_table_path);

    Error::new_spanned(
        foreign_key_attribute,
        format!(
            "The `{table_accessor}` table is an outbox, which takes no foreign key: remove `#[foreign_key(...)]` and the `#[referenced_by]` that names the `{table_accessor}` table on the `{referenced_table_accessor}` table in `{referenced_table_path}`, and check the row that a message refers to in a `before(send)` hook"
        ),
    )
}

pub fn referenced_by_on_outbox(
    referenced_by_attribute: &impl ToTokens,
    table_accessor: &Ident,
    referencing_table: &ReferencingTable,
) -> Error {
    let ReferencingTable {
        path,
        table_accessor: referencing_table_accessor,
    } = referencing_table;

    let path = written_path(path);

    Error::new_spanned(
        referenced_by_attribute,
        format!(
            "The `{table_accessor}` table is an outbox, whose rows SpacetimeDB deletes once it has delivered them, outside SpacetimeDSL, so no foreign key can reference it: remove `#[referenced_by(...)]`, and the `#[foreign_key]` of the `{referencing_table_accessor}` table in `{path}` that references it"
        ),
    )
}

pub fn set_on_update_column_on_outbox(column_name: &Ident, table_accessor: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        format!(
            "The `{table_accessor}` table is an outbox, whose rows are never updated, so the `{column_name}` column can't take the `set_on_update` role: remove the column, or rename it and remove `#[set_on_update]` from it"
        ),
    )
}

pub fn marker_column_on_outbox(column_name: &Ident, table_accessor: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        format!(
            "The `{table_accessor}` table is an outbox, whose rows are never soft-deleted, so the `{column_name}` column can't take the soft-delete marker role: remove the column, or rename it and remove `#[set_on_soft_delete]` from it"
        ),
    )
}

pub fn hook_beyond_send_on_outbox(hook: Span, kind: HookKind, table_accessor: &Ident) -> Error {
    let HookKind { timing, operation } = kind;

    let written_hook = format!("{}({})", timing_word(timing), operation_word(operation));

    Error::new(
        hook,
        format!(
            "The `{table_accessor}` table is an outbox, whose rows are only inserted, through `send_{table_accessor}`, so it takes no `{written_hook}` hook: remove it from `hook(...)`"
        ),
    )
}

pub fn insert_hook_on_outbox(hook: Span, timing: Timing, table_accessor: &Ident) -> Error {
    let timing = timing_word(timing);

    Error::new(
        hook,
        format!(
            "The `{table_accessor}` table is an outbox, whose insert is `send_{table_accessor}`: write `{timing}(send)` in place of `{timing}(insert)`"
        ),
    )
}

// `#[primary_key]`, `#[index]` and `#[unique]`

pub fn missing_primary_key(struct_name: &Ident) -> Error {
    Error::new_spanned(
        struct_name,
        "Your table should have a `#[primary_key]` column!",
    )
}

pub fn primary_key_prefixed_with_table_name(column_name: &Ident, table_accessor: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        format!(
            "A #[primary_key] column must not be prefixed with the table's name! Use `{}` instead of `{}`.",
            column_name
                .to_string()
                .strip_prefix(&format!("{table_accessor}_"))
                .unwrap_or("id"),
            column_name,
        ),
    )
}

pub fn single_column_index_on_singleton(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        format!(
            "`#[index]` and `#[unique]` are not allowed on singleton tables! Found index on column `{column_name}`.",
        ),
    )
}

pub fn multiple_single_column_indices_on_column(
    column_name: &Ident,
    first_index_name: &Ident,
    second_index_name: &Ident,
) -> Error {
    Error::new_spanned(
        second_index_name,
        format!(
            "The column `{column_name}` has two single-column indices, `{first_index_name}` and `{second_index_name}`! Its lookup methods come from one of them, so the other would generate nothing. Remove one."
        ),
    )
}

// `#[create_wrapper]` and `#[use_wrapper]`

pub fn primary_key_without_wrapper(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "A #[primary_key] column must be accompanied by `#[create_wrapper]` or `#[use_wrapper]`!",
    )
}

pub fn multiple_wrappers(wrapper_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        wrapper_attribute,
        "Only one of `#[create_wrapper]` or `#[use_wrapper]` is allowed per column!",
    )
}

pub fn missing_use_wrapper_path(use_wrapper_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        use_wrapper_meta,
        "PathToWrapperType must be set in `#[use_wrapper(PathToWrapperType)]`, e.g. `EntityId` or `crate::entity::EntityId`.",
    )
}

pub fn invalid_create_wrapper_name(create_wrapper_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        create_wrapper_meta,
        "Failed to parse NameForWrapperType in `#[create_wrapper(NameForWrapperType)]`. Expected a valid Rust ident like `EntityId`.",
    )
}

pub fn invalid_use_wrapper_path(use_wrapper_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        use_wrapper_meta,
        "Failed to parse PathToWrapperType in `#[use_wrapper(PathToWrapperType)]`. Expected a valid Rust path like `EntityId` or `crate::entity::EntityId`.",
    )
}

// `#[auto_gen]`

pub fn multiple_auto_gen_attributes(auto_gen_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        auto_gen_attribute,
        "Only one `#[auto_gen]` is allowed per column!",
    )
}

pub fn invalid_uuid_version(auto_gen_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        auto_gen_attribute,
        "Expected `#[auto_gen(v4)]` or `#[auto_gen(v7)]`!",
    )
}

pub fn auto_gen_on_singleton_with_default(auto_gen_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        auto_gen_attribute,
        "`#[auto_gen]` is not allowed on a `singleton(with_default)` table, because views aren't able to access UUID generators!",
    )
}

pub fn auto_gen_column_type_mismatch(column_type: &Type) -> Error {
    Error::new_spanned(
        column_type,
        format!(
            "A column with `#[auto_gen]` should have the type `spacetimedb::Uuid`! Found: {}",
            column_type.to_token_stream()
        ),
    )
}

pub fn auto_gen_column_not_private(visibility: &Visibility) -> Error {
    Error::new_spanned(
        visibility,
        format!(
            "A column with `#[auto_gen]` should be private, because its value is generated and should never change! Found: {}",
            written_visibility(visibility)
        ),
    )
}

pub fn auto_gen_with_used_wrapper(auto_gen_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        auto_gen_attribute,
        "A column with `#[auto_gen]` must be accompanied by `#[create_wrapper]`, not `#[use_wrapper(...)]`!",
    )
}

pub fn auto_gen_without_wrapper(auto_gen_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        auto_gen_attribute,
        "A column with `#[auto_gen]` must be accompanied by `#[create_wrapper]`!",
    )
}

// `#[creation_default]`

pub fn multiple_creation_default_attributes(creation_default_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "Only one `#[creation_default]` is allowed per column!",
    )
}

pub fn creation_default_without_expression(creation_default_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "Expected an expression in `#[creation_default(...)]`, e.g. `#[creation_default(0)]` or `#[creation_default(String::new())]`: the value `create_<table>` fills this column with!",
    )
}

pub fn creation_default_on_singleton_with_default(
    creation_default_attribute: &impl ToTokens,
) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "`#[creation_default]` is not allowed on a `singleton(with_default)` table, because it has no create method! Its `DefaultSingleton::get_default` supplies the whole default row.",
    )
}

pub fn creation_default_on_auto_inc_column(creation_default_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "`#[creation_default]` is not allowed on an `#[auto_inc]` column, because SpacetimeDB fills it on create!",
    )
}

pub fn creation_default_on_auto_gen_column(creation_default_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "`#[creation_default]` is not allowed on an `#[auto_gen]` column, because the create method generates its UUID!",
    )
}

pub fn creation_default_on_set_on_create_column(
    creation_default_attribute: &impl ToTokens,
) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "`#[creation_default]` is not allowed on the column with the `set_on_create` role, because the create method sets it to the current time!",
    )
}

pub fn creation_default_on_set_on_update_column(
    creation_default_attribute: &impl ToTokens,
) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "`#[creation_default]` is not allowed on the column with the `set_on_update` role, because the create method fills it in!",
    )
}

pub fn creation_default_on_marker_column(creation_default_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "`#[creation_default]` is not allowed on the soft-delete marker column, because a new row always starts unmarked!",
    )
}

pub fn creation_default_on_primary_key_column(creation_default_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "`#[creation_default]` is not allowed on a primary key column! Every created row would get the same key, which SpacetimeDB rejects from the second row on.",
    )
}

pub fn creation_default_on_unique_column(creation_default_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        creation_default_attribute,
        "`#[creation_default]` is not allowed on a `#[unique]` column! Every created row would get the same value, which the unique constraint rejects from the second row on.",
    )
}

// `#[disallow]`

pub fn multiple_disallow_attributes(disallow_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        disallow_attribute,
        "Only one `#[disallow]` is allowed per column! Name all its rules in one list.",
    )
}

pub fn disallow_without_rules(disallow_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        disallow_attribute,
        "`#[disallow(...)]` has to name at least one rule, e.g. `#[disallow(zero)]`!",
    )
}

pub fn repeated_disallow_rule(rule: &Path) -> Error {
    Error::new_spanned(
        rule,
        format!(
            "`{}` is given twice in `#[disallow(...)]`! Remove this one.",
            rule.to_token_stream()
        ),
    )
}

pub fn disallow_zero_on_unsupported_type(column_type: &Type) -> Error {
    Error::new_spanned(
        column_type,
        format!(
            "`#[disallow(zero)]` is only allowed on unsigned integer and `Uuid` columns, whose `0` or `Uuid::NIL` it forbids! Found: {}",
            column_type.to_token_stream()
        ),
    )
}

pub fn disallow_zero_with_set_zero_strategy(disallow_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        disallow_attribute,
        "`#[disallow(zero)]` is not allowed together with `on_delete = SetZero`, which writes `0` or `Uuid::NIL` into this column when the referenced row is deleted! Remove `zero`, or choose another strategy, such as `on_delete = Delete`.",
    )
}

pub fn disallow_zero_with_zero_creation_default(
    creation_default: &impl ToTokens,
    written_creation_default: &str,
    zero_value: &str,
) -> Error {
    Error::new_spanned(
        creation_default,
        format!(
            "`#[creation_default({written_creation_default})]` fills this column with `{zero_value}`, which `#[disallow(zero)]` forbids! Choose another default, or remove `zero`."
        ),
    )
}

pub fn disallow_change_on_unsupported_type(column_type: &Type) -> Error {
    Error::new_spanned(
        column_type,
        format!(
            "`#[disallow(decreasing)]` and `#[disallow(increasing)]` are only allowed on the integer and float columns `u8`–`u128`, `i8`–`i128`, `f32` and `f64`, whose values are ordered! Found: {}",
            column_type.to_token_stream()
        ),
    )
}

pub fn disallow_decreasing_and_increasing(
    disallow_attribute: &impl ToTokens,
    column_name: &Ident,
) -> Error {
    Error::new_spanned(
        disallow_attribute,
        format!(
            "`decreasing` and `increasing` together forbid every change of `{column_name}`! Remove both and make the column private (no visibility modifier), so it has no setter and does not change."
        ),
    )
}

pub fn disallow_change_on_primary_key_column(
    disallow_attribute: &impl ToTokens,
    rule: &str,
) -> Error {
    Error::new_spanned(
        disallow_attribute,
        format!(
            "`#[disallow({rule})]` is not allowed on a primary key column, which an update never changes, because it finds the row by it! Remove `{rule}`."
        ),
    )
}

pub fn disallow_change_on_private_column(
    disallow_attribute: &impl ToTokens,
    rule: &str,
    column_name: &Ident,
) -> Error {
    Error::new_spanned(
        disallow_attribute,
        format!(
            "`#[disallow({rule})]` needs a column with a setter, but `{column_name}` is private, so no DSL method changes it! Make the column `pub`, or remove `{rule}`."
        ),
    )
}

pub fn disallow_decreasing_with_set_zero_strategy(disallow_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        disallow_attribute,
        "`#[disallow(decreasing)]` is not allowed together with `on_delete = SetZero`, which lowers this column to `0` when the referenced row is deleted! Remove `decreasing`, or choose another strategy, such as `on_delete = Delete`.",
    )
}

// `set_on_create` and `set_on_update`

pub fn set_on_create_and_set_on_update(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "A column cannot be both `set_on_create` and `set_on_update`.",
    )
}

pub fn bare_timestamp_on_singleton_with_default(column_type: &Type) -> Error {
    Error::new_spanned(
        column_type,
        format!(
            "A column on a `singleton(with_default)` table should have the type `Option<spacetimedb::Timestamp>`! Found: {}",
            column_type.to_token_stream()
        ),
    )
}

pub fn multiple_set_on_create_columns(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "Multiple columns claim the `set_on_create` role! Only one column is allowed.",
    )
}

pub fn set_on_create_column_type_mismatch(
    column_type: &Type,
    singleton: Option<SingletonKind>,
) -> Error {
    Error::new_spanned(
        column_type,
        format!(
            "A column with the `set_on_create` role should have the type `{}`! Found: {}",
            match singleton {
                Some(SingletonKind::WithDefault) => "Option<spacetimedb::Timestamp>",
                _ => "spacetimedb::Timestamp",
            },
            column_type.to_token_stream()
        ),
    )
}

pub fn set_on_create_column_not_private(visibility: &Visibility) -> Error {
    Error::new_spanned(
        visibility,
        format!(
            "A column with the `set_on_create` role should have no visibility modifier! Found: {}",
            written_visibility(visibility)
        ),
    )
}

pub fn multiple_set_on_update_columns(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "Multiple columns claim the `set_on_update` role! Only one column is allowed.",
    )
}

pub fn set_on_update_column_without_update_method(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "A column with the `set_on_update` role requires the `update` method to be enabled in `#[dsl(method(update = true))]`!",
    )
}

pub fn set_on_update_column_type_mismatch(column_type: &Type) -> Error {
    Error::new_spanned(
        column_type,
        format!(
            "A column with the `set_on_update` role should have the type `spacetimedb::Timestamp` or `Option<spacetimedb::Timestamp>`! Found: {}",
            column_type.to_token_stream()
        ),
    )
}

pub fn set_on_update_column_not_private(visibility: &Visibility) -> Error {
    Error::new_spanned(
        visibility,
        format!(
            "A column with the `set_on_update` role should have no visibility modifier! Found: {}",
            written_visibility(visibility)
        ),
    )
}

// Soft deletion

pub fn soft_delete_method_without_marker_column(
    soft_delete_method_argument: &impl ToTokens,
) -> Error {
    Error::new_spanned(
        soft_delete_method_argument,
        format!(
            "`#[dsl(method(soft_delete = true))]` requires a column which the soft deletion writes!\nName a column {} and give it the type `bool`, name a column {} and give it the type `Option<spacetimedb::Timestamp>`, or put `#[set_on_soft_delete]` on a column of either type.",
            column_role::or_separated(&column_role::SOFT_DELETE_FLAG_COLUMN_NAMES),
            column_role::or_separated(&column_role::SOFT_DELETE_TIMESTAMP_COLUMN_NAMES),
        ),
    )
}

pub fn marker_column_on_table_not_soft_deletable(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "This column claims the soft-delete marker role, but the table is not soft-deletable!\nAdd `#[dsl(method(soft_delete = true))]` to the table, or rename the column and remove `#[set_on_soft_delete]` from it.",
    )
}

pub fn marker_column_type_mismatch(column_type: &Type, kind: SoftDeleteMarkerKind) -> Error {
    Error::new_spanned(
        column_type,
        format!(
            "A column with the soft-delete marker role should have the type `{}`! Found: {}",
            match kind {
                SoftDeleteMarkerKind::Flag => "bool",
                SoftDeleteMarkerKind::Timestamp => "Option<spacetimedb::Timestamp>",
            },
            column_type.to_token_stream()
        ),
    )
}

pub fn set_on_soft_delete_column_type_mismatch(column_type: &Type) -> Error {
    Error::new_spanned(
        column_type,
        format!(
            "A column with `#[set_on_soft_delete]` should have the type `bool` or `Option<spacetimedb::Timestamp>`! Found: {}",
            column_type.to_token_stream()
        ),
    )
}

pub fn multiple_marker_columns(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "Multiple columns claim the soft-delete marker role! Only one column is allowed.",
    )
}

pub fn marker_column_not_private(visibility: &Visibility) -> Error {
    Error::new_spanned(
        visibility,
        format!(
            "A column with the soft-delete marker role should have no visibility modifier! Found: {}\nOnly DSL methods are allowed to set this column, and they do it internally, so it has a getter but no setter.",
            written_visibility(visibility)
        ),
    )
}

pub fn soft_delete_method_on_singleton(soft_delete_method_argument: &impl ToTokens) -> Error {
    Error::new_spanned(
        soft_delete_method_argument,
        format!(
            "`#[dsl(method(soft_delete = true))]` is not allowed on a singleton table!\n{SINGLETON_IS_NEVER_SOFT_DELETABLE} Remove `soft_delete = true`."
        ),
    )
}

pub fn soft_delete_method_with_marker_column_on_singleton(
    soft_delete_method_argument: &impl ToTokens,
    marker_column_name: &str,
) -> Error {
    Error::new_spanned(
        soft_delete_method_argument,
        format!(
            "`#[dsl(method(soft_delete = true))]` is not allowed on a singleton table!\n{SINGLETON_IS_NEVER_SOFT_DELETABLE} Remove `soft_delete = true` and the `{marker_column_name}` column."
        ),
    )
}

pub fn marker_column_on_singleton(
    marker_column_identifier: &Ident,
    marker_column_name: &str,
) -> Error {
    Error::new_spanned(
        marker_column_identifier,
        format!(
            "This column claims the soft-delete marker role, but a singleton table is never soft-deletable!\n{SINGLETON_IS_NEVER_SOFT_DELETABLE} Remove the `{marker_column_name}` column."
        ),
    )
}

// `#[foreign_key]`

pub fn foreign_key_without_wrapper(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "A #[foreign_key] column must be accompanied by `#[use_wrapper]`!",
    )
}

pub fn foreign_key_with_created_wrapper(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "A #[foreign_key] column must be accompanied by `#[use_wrapper]`, not `#[create_wrapper]`!",
    )
}

pub fn foreign_key_without_index(foreign_key_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_attribute,
        "`#[foreign_key]` is only allowed in combination with `#[primary_key]`, `#[unique]` or `#[index]`!",
    )
}

pub fn multiple_foreign_keys(foreign_key_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_attribute,
        "`#[foreign_key]` is only allowed once per column!",
    )
}

pub fn missing_foreign_key_path(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "PathToTable must be set in `#[foreign_key(path = PathToTable)]`, e.g. `path = crate::path::to::my::table`. Supply the path to the referenced table.",
    )
}

pub fn missing_foreign_key_table(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "TableAccessor must be set in `#[foreign_key(table = TableAccessor)]`, e.g. `table = my_table`. Supply the accessor of the referenced table.",
    )
}

pub fn missing_foreign_key_column(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "PrimaryKeyColumnName must be set in `#[foreign_key(column = PrimaryKeyColumnName)]`, e.g. `column = id`. Supply the name of the primary key column in the referenced table.",
    )
}

pub fn set_zero_strategy_on_private_column(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "`OnDeleteStrategy::SetZero` is only allowed on non-private columns, because setters are only generated for non-private columns (column-level mutability constraints)!",
    )
}

pub fn set_zero_strategy_on_unsupported_type(column_type: &Type) -> Error {
    Error::new_spanned(
        column_type,
        format!(
            "`OnDeleteStrategy::SetZero` is only allowed on unsigned integer and `Uuid` columns, which it sets to `0` or `Uuid::NIL`, the values that reference no row! Found: {}",
            column_type.to_token_stream()
        ),
    )
}

pub fn set_zero_strategy_on_primary_key_column(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "`OnDeleteStrategy::SetZero` is not allowed on a primary key column!\nClearing it would write the row back under the key `0` or `Uuid::NIL`, where the write finds no row or another one. Choose another strategy, such as `on_delete = Delete`.",
    )
}

pub fn set_zero_strategy_on_unique_column(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "`OnDeleteStrategy::SetZero` is not allowed on a `#[unique]` column!\nA second cleared row would repeat `0` or `Uuid::NIL`, which the unique constraint rejects. Remove `#[unique]`, or choose another strategy, such as `on_delete = Delete`.",
    )
}

pub fn set_zero_strategy_on_unique_multi_column_index_column(
    foreign_key_meta: &impl ToTokens,
    unique_index: &AccessorArgument,
) -> Error {
    let accessor = &unique_index.accessor;

    Error::new_spanned(
        foreign_key_meta,
        format!(
            "`OnDeleteStrategy::SetZero` is not allowed on a column of the unique multi-column index `{accessor}`!\nTwo cleared rows which agree in the index's other columns would repeat its values, and SpacetimeDSL checks the index only when a row is created or updated. Remove `unique_index({unique_index})`, or choose another strategy, such as `on_delete = Delete`."
        ),
    )
}

pub fn delete_strategy_without_delete_method(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "`OnDeleteStrategy::Delete` is only allowed when the table has a delete method (`#[dsl(method(delete = true))]`)!",
    )
}

pub fn soft_delete_strategy_on_table_not_soft_deletable(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "`OnDeleteStrategy::SoftDelete` is only allowed when this table is soft-deletable (`#[dsl(method(soft_delete = true))]`)!\nThe strategy retires the rows of this table, which needs a marker column for the DSL to write.",
    )
}

pub fn set_none_strategy_not_implemented(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "Because Option is currently not allowed on primary_key and unique/btree indices, `OnDeleteStrategy::SetNone` isn't implemented yet. `OnDeleteStrategy` must be one of `Error`, `Delete`, `SoftDelete`, `SetZero` or `Ignore` in `#[foreign_key(on_delete = OnDeleteStrategy)]`, e.g. `on_delete = Delete`.",
    )
}

pub fn unknown_on_delete_strategy(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "`OnDeleteStrategy` must be one of `Error`, `Delete`, `SoftDelete`, `SetNone`, `SetZero` or `Ignore` in `#[foreign_key(on_delete = OnDeleteStrategy)]`, e.g. `on_delete = Delete`.",
    )
}

pub fn delete_strategy_in_on_soft_delete(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "`OnDeleteStrategy::Delete` is not allowed in `on_soft_delete`! Soft-deleting a row must not physically remove the rows which reference it. `on_soft_delete` must be one of `Error`, `SoftDelete` or `Ignore`.",
    )
}

pub fn set_zero_strategy_in_on_soft_delete(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "`OnDeleteStrategy::SetZero` is not allowed in `on_soft_delete`! Soft deletion preserves the row, so clearing the foreign key column would destroy what it preserved. `on_soft_delete` must be one of `Error`, `SoftDelete` or `Ignore`.",
    )
}

pub fn unknown_on_soft_delete_strategy(foreign_key_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        foreign_key_meta,
        "`OnDeleteStrategy` must be one of `Error`, `SoftDelete` or `Ignore` in `#[foreign_key(on_soft_delete = OnDeleteStrategy)]`, e.g. `on_soft_delete = SoftDelete`.",
    )
}

pub fn foreign_key_columns_type_mismatch(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "All foreign key columns which reference the same primary key of another table should have the same type",
    )
}

pub fn foreign_key_columns_path_mismatch(column_name: &Ident) -> Error {
    Error::new_spanned(
        column_name,
        "All foreign key columns which reference the same primary key of another table should have the same path! Spell both paths the same way; a leading `::` makes no difference.",
    )
}

pub fn referenced_row_method_on_singleton(argument: &impl ToTokens) -> Error {
    Error::new_spanned(
        argument,
        "`referenced_row_method` has no effect on a singleton table, whose injected primary key has no wrapper type to add the method to! Remove it.",
    )
}

pub fn referenced_row_method_on_primary_key_column(argument: &impl ToTokens) -> Error {
    Error::new_spanned(
        argument,
        "`referenced_row_method` has no effect on a foreign key on the primary key, which adds no such method: the row it references has the key's own value! Remove it.",
    )
}

pub fn referenced_row_methods_with_the_same_name(
    column_name: &Ident,
    other_column_name: &Ident,
    method_name: &Ident,
    wrapper_struct_name: &Ident,
) -> Error {
    Error::new_spanned(
        column_name,
        format!(
            "The foreign key columns `{other_column_name}` and `{column_name}` would both add `{method_name}` to `{wrapper_struct_name}`! Rename one of them, or add `referenced_row_method = false` to the `#[foreign_key]` of one."
        ),
    )
}

// `#[referenced_by]`

pub fn referenced_by_without_primary_key(referenced_by_attribute: &impl ToTokens) -> Error {
    Error::new_spanned(
        referenced_by_attribute,
        "`#[referenced_by]` is only allowed in combination with `#[primary_key]`!",
    )
}

pub fn repeated_referenced_by(referencing_table_name: &Ident) -> Error {
    Error::new_spanned(
        referencing_table_name,
        format!(
            "`#[referenced_by(table = {referencing_table_name})]` is given twice! Name each table which references this one once, however many foreign keys it has to it."
        ),
    )
}

pub fn missing_referenced_by_path(referenced_by_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        referenced_by_meta,
        "PathToTable must be set in `#[referenced_by(path = PathToTable)]`, e.g. `path = crate::path::to::my::table`.",
    )
}

pub fn missing_referenced_by_table(referenced_by_meta: &impl ToTokens) -> Error {
    Error::new_spanned(
        referenced_by_meta,
        "TableAccessor must be set in `#[referenced_by(table = TableAccessor)]`, e.g. `table = my_table`. Supply the accessor of the referencing table.",
    )
}
