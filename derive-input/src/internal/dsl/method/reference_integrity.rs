//! The checks a generated method runs before it writes: that every foreign key still points
//! at a row that exists, and that no unique multi-column index is about to be violated.
//!
//! SpacetimeDB enforces neither. A unique multi-column index is not a SpacetimeDB feature at
//! all, so its uniqueness is checked in generated code, and referential integrity is checked
//! on create and on update because the delete side is handled by the on-delete strategies.

use {
    super::{index, message, naming},
    crate::{
        api::{
            db::{index::IndexType, table::SpacetimeDBTable},
            dsl::foreign_key::ForeignKey,
            runtime,
        },
        internal::{
            column::{ColumnTypeKind, InternalColumn},
            dsl::{one_or_multiple::OneOrMultiple, singleton},
            spacetimedb,
        },
    },
    itertools::Itertools,
    proc_macro2::TokenStream,
    quote::{TokenStreamExt, format_ident, quote},
    syn::Ident,
};

#[derive(PartialEq, strum::Display)]
pub enum Action {
    Create,
    /// `send_<outbox>`, the create of an outbox.
    Send,
    Get,
    Update,
    Delete,
}

/// The scaffolding both reference-integrity builders share: skip the columns the mode does
/// not check, skip the columns without a foreign key, and wrap the mode's own check in the
/// guard that keeps it from running on a column that holds no reference yet.
fn reference_integrity_checks(
    columns: &[InternalColumn],
    skip_private_columns: bool,
    build_check: impl Fn(&InternalColumn, &ForeignKey) -> TokenStream,
) -> Vec<TokenStream> {
    let mut reference_integrity_checks = vec![];

    for column in columns {
        if skip_private_columns
            && matches!(
                column.rust_field_visibility,
                crate::api::rust::visibility::RustVisibility::Private
            )
        {
            continue;
        }

        let foreign_key = match &column.spacetimedsl_column_foreign_key {
            Some(foreign_key) => foreign_key,
            None => continue,
        };

        let check = build_check(column, foreign_key);

        let referencing_table_column_name = &column.rust_field_name;

        reference_integrity_checks.push(match column.rust_field_type_kind {
            ColumnTypeKind::UnsignedInteger => quote! {
                if #referencing_table_column_name.ne(&0) {
                    #check
                }
            },
            ColumnTypeKind::Optional => quote! {
                if #referencing_table_column_name.is_some() {
                    #check
                }
            },
            ColumnTypeKind::UUID => {
                let nil = spacetimedb::uuid_nil();

                quote! {
                    if #referencing_table_column_name.ne(&#nil) {
                        #check
                    }
                }
            }
            ColumnTypeKind::String
            | ColumnTypeKind::Bool
            | ColumnTypeKind::Timestamp
            | ColumnTypeKind::FileRef
            | ColumnTypeKind::Other
            | ColumnTypeKind::SignedInteger
            | ColumnTypeKind::Float => quote! {
                #check
            },
        });
    }

    reference_integrity_checks
}

/// How documentation names the value a foreign key column of this kind holds when it
/// references no row: the value the guard in `reference_integrity_checks` lets through
/// unchecked. `None` for a kind every value of which is checked.
pub fn documented_value_referencing_no_row(kind: ColumnTypeKind) -> Option<&'static str> {
    match kind {
        ColumnTypeKind::UnsignedInteger => Some("`0`"),
        ColumnTypeKind::Optional => Some("`None`"),
        ColumnTypeKind::UUID => Some("`Uuid::NIL`"),
        ColumnTypeKind::String
        | ColumnTypeKind::Bool
        | ColumnTypeKind::Timestamp
        | ColumnTypeKind::FileRef
        | ColumnTypeKind::Other
        | ColumnTypeKind::SignedInteger
        | ColumnTypeKind::Float => None,
    }
}

/// The value a foreign key column of this kind holds when it references no row, as an
/// expression: `0` or `Uuid::NIL`. `None` for a kind every value of which references a row,
/// and for `Option`, whose `None` is not a value of the referenced key.
pub fn value_referencing_no_row(kind: ColumnTypeKind) -> Option<TokenStream> {
    match kind {
        ColumnTypeKind::UnsignedInteger => Some(quote! { 0 }),
        ColumnTypeKind::UUID => Some(spacetimedb::uuid_nil()),
        _ => None,
    }
}

/// `<path>::<Table>Table::get_by_primary_key(#dsl, #primary_key)`: the lookup of the row
/// `foreign_key` references, through the table type of the referenced table, so that nothing
/// reports a missing method when the referenced table is rejected.
pub fn referenced_row_lookup(
    foreign_key: &ForeignKey,
    dsl: &TokenStream,
    primary_key: &TokenStream,
) -> TokenStream {
    let referenced_table_path = &foreign_key.path;
    let referenced_table_type = naming::table_type_name(&foreign_key.table_accessor);
    let get_by_primary_key = naming::get_by_primary_key_method_name();

    quote! {
        #referenced_table_path::#referenced_table_type::#get_by_primary_key(#dsl, #primary_key)
    }
}

/// `&read_only_dsl(self.ctx())`, the DSL a write method looks a referenced row up through.
fn read_only_dsl_of_self() -> TokenStream {
    let read_only_dsl = runtime::read_only_dsl_call(&quote! { self.ctx() });

    quote! { &#read_only_dsl }
}

pub fn reference_integrity_checks_on_create(
    spacetimedb_table: &SpacetimeDBTable,
    columns: &[InternalColumn],
) -> Vec<TokenStream> {
    reference_integrity_checks(columns, false, |column, foreign_key| {
        let referencing_table_name = &spacetimedb_table.accessor;
        let referencing_table_name_as_string = referencing_table_name.to_string();
        let referencing_table_column_name = &column.rust_field_name;
        let referencing_table_column_getter_name =
            naming::getter_name(referencing_table_column_name);
        let referenced_primary_key = index::lookup_argument_from_row(
            referencing_table_name,
            referencing_table_column_name,
            column.rust_field_type_kind,
        );

        let reference_integrity_violation_error =
            runtime::reference_integrity_violation_on_create_or_update(
                &referencing_table_name_as_string,
                &quote! { Create },
                &message::single_column_and_value(
                    referencing_table_column_name,
                    &quote! { #referencing_table_name.#referencing_table_column_getter_name().value() },
                ),
            );

        let referenced_row_lookup = referenced_row_lookup(
            foreign_key,
            &read_only_dsl_of_self(),
            &referenced_primary_key,
        );

        quote! {
            match #referenced_row_lookup {
                Ok(_) => {},
                Err(_) => {
                    return Err(#reference_integrity_violation_error);
                }
            };
        }
    })
}

/// Why the generated update may unwrap the stored row: `look_up_the_stored_row` looks it up by
/// its primary key and returns when it finds none, before anything is compared with it.
const STORED_ROW_LOOKED_UP: &str =
    "the stored row is looked up by its primary key before the row to write is compared with it";

/// `if <found>.is_none() { <found> = <the stored row, or return a NotFoundError>; }`: look up
/// the stored row of the row about to be written by its primary key, unless an earlier check
/// did so already.
///
/// `is_singleton` decides how the lookup finds the row. Every other table reads its primary key
/// off the row through the key's wrapper, but a singleton's injected `id: u8` has neither a
/// getter nor a wrapper, so the lookup names its only legal value instead.
pub fn look_up_the_stored_row(
    table_accessor: &Ident,
    field_name_for_found_value: &Ident,
    primary_key_column: &InternalColumn,
    is_singleton: bool,
) -> TokenStream {
    let primary_key_column_name = &primary_key_column.rust_field_name;

    // The stored row is looked up by the primary key value of the row to write, so a missing
    // row is reported with that value.
    let (primary_key_value, missing_row) = match is_singleton {
        true => {
            let primary_key_value = singleton::primary_key_value();

            (
                quote! { &#primary_key_value },
                message::singleton_primary_key(),
            )
        }
        false => {
            let getter_name = naming::getter_name(primary_key_column_name);
            let primary_key_value = quote! { #table_accessor.#getter_name().value() };
            let missing_row =
                message::single_column_and_value(primary_key_column_name, &primary_key_value);

            (primary_key_value, missing_row)
        }
    };

    let not_found_error = runtime::not_found_error(&table_accessor.to_string(), &missing_row);

    quote! {
        if #field_name_for_found_value.is_none() {
            #field_name_for_found_value = match self.db().#table_accessor().#primary_key_column_name().find(#primary_key_value) {
                Some(#table_accessor) => Some(#table_accessor),
                None => {
                    return Err(#not_found_error);
                }
            };
        }
    }
}

/// `<found>.as_ref().expect(…)`: the stored row `look_up_the_stored_row` bound.
pub fn stored_row(field_name_for_found_value: &Ident) -> TokenStream {
    quote! {
        #field_name_for_found_value.as_ref().expect(#STORED_ROW_LOOKED_UP)
    }
}

/// The checks an update runs on each non-private foreign key column whose value changes: that
/// the new value references a row. The stored row it compares with is looked up by
/// `look_up_the_stored_row`.
pub fn reference_integrity_checks_on_update(
    spacetimedb_table: &SpacetimeDBTable,
    columns: &[InternalColumn],
    field_name_for_found_value: &Ident,
    primary_key_column: &InternalColumn,
    is_singleton: bool,
) -> Vec<TokenStream> {
    let referencing_table_name = &spacetimedb_table.accessor;
    let stored_row_lookup = look_up_the_stored_row(
        referencing_table_name,
        field_name_for_found_value,
        primary_key_column,
        is_singleton,
    );
    let stored = stored_row(field_name_for_found_value);

    reference_integrity_checks(columns, true, |column, foreign_key| {
        let referencing_table_name_as_string = referencing_table_name.to_string();
        let referencing_table_column_name = &column.rust_field_name;
        let referencing_table_column_getter_name =
            naming::getter_name(referencing_table_column_name);
        let referenced_primary_key = index::lookup_argument_from_row(
            referencing_table_name,
            referencing_table_column_name,
            column.rust_field_type_kind,
        );

        let reference_integrity_violation_error =
            runtime::reference_integrity_violation_on_create_or_update(
                &referencing_table_name_as_string,
                &quote! { Update },
                &message::single_column_and_value(
                    referencing_table_column_name,
                    referencing_table_column_name,
                ),
            );

        let referenced_row_lookup = referenced_row_lookup(
            foreign_key,
            &read_only_dsl_of_self(),
            &referenced_primary_key,
        );

        quote! {
            #stored_row_lookup
            if #stored.#referencing_table_column_getter_name().ne(&#referencing_table_name.#referencing_table_column_getter_name()) {
                match #referenced_row_lookup {
                    Ok(_) => {},
                    Err(_) => return Err(#reference_integrity_violation_error)
                };
            }
        }
    })
}

pub fn multi_column_index_checks(
    action: Action,
    table_accessor: &Ident,
    field_name_for_found_value: &Ident,
    spacetimedb_table: &SpacetimeDBTable,
    internal_columns: &[InternalColumn],
    primary_key_column_name: &Ident,
) -> Vec<TokenStream> {
    let mut multi_column_index_checks = vec![];

    for multi_column_index in &spacetimedb_table.multi_column_indices {
        let index_column_names: &[Ident] = match &multi_column_index.index_type {
            IndexType::BTreeMultiColumn { columns } | IndexType::HashMultiColumn { columns } => {
                columns
            }
            _ => {
                continue;
            }
        };

        if !multi_column_index.is_unique {
            continue;
        }

        let internal_column_named = |column_name: &Ident| {
            internal_columns
                .iter()
                .find(|c| c.rust_field_name.eq(column_name))
                .expect("A multi-column index column should exist in the internal columns")
        };

        let table_handle_method = &multi_column_index.table_handle_method;

        // Built from the same ordered column list as the message, so the placeholder count
        // and the getter count cannot drift apart.
        let row_value_getters = index_column_names
            .iter()
            .map(|column_name| row_value_getter(internal_column_named(column_name), table_accessor))
            .collect_vec();

        let mut multi_column_index_check = unique_multi_column_index_check(
            &action,
            table_accessor,
            field_name_for_found_value,
            table_handle_method,
            index_column_names,
            &row_value_getters,
        );

        let unique_constraint_violation_error = unique_multi_column_index_violation(
            &action,
            table_accessor,
            index_column_names,
            &row_value_getters,
        );

        let return_unique_constraint_violation_error = quote! {
            return Err(#unique_constraint_violation_error);
        };

        let on_some = match action {
            Action::Create | Action::Send | Action::Get | Action::Delete => {
                return_unique_constraint_violation_error
            }
            Action::Update => {
                quote! {
                    if #field_name_for_found_value.#primary_key_column_name.ne(&#table_accessor.#primary_key_column_name) {
                        #return_unique_constraint_violation_error
                    }
                }
            }
        };

        multi_column_index_check.append_all(quote! {
            match &#field_name_for_found_value {
                Some(#field_name_for_found_value) => {
                    #on_some
                },
                _ => {},
            };
        });

        multi_column_index_checks.push(multi_column_index_check);
    }

    multi_column_index_checks
}

fn row_value_getter(internal_column: &InternalColumn, table_accessor: &Ident) -> TokenStream {
    let column_name = &internal_column.rust_field_name;

    if internal_column.rust_field_type_kind == ColumnTypeKind::String {
        quote! { &#table_accessor.#column_name }
    } else {
        quote! { #table_accessor.#column_name }
    }
}

pub fn unique_multi_column_index_check(
    action: &Action,
    table_accessor: &Ident,
    field_name_for_found_value: &Ident,
    table_handle_method: &Ident,
    index_column_names: &[Ident],
    row_value_getters: &[TokenStream],
) -> TokenStream {
    let unique_constraint_violation_error = unique_multi_column_index_violation(
        action,
        table_accessor,
        index_column_names,
        row_value_getters,
    );

    quote! {
        #field_name_for_found_value = match self.db().#table_accessor().#table_handle_method().filter((#(#row_value_getters),*)).at_most_one() {
            Ok(#table_accessor) => #table_accessor,
            Err(_) => return Err(#unique_constraint_violation_error),
        };
    }
}

/// The unique-constraint violation of a unique multi-column index that already holds a row
/// with these values, which SpacetimeDSL rather than SpacetimeDB detects.
fn unique_multi_column_index_violation(
    action: &Action,
    table_accessor: &Ident,
    index_column_names: &[Ident],
    row_value_getters: &[TokenStream],
) -> TokenStream {
    runtime::unique_constraint_violation(
        &table_accessor.to_string(),
        &format_ident!("{action}"),
        &quote! { SpacetimeDSL },
        &OneOrMultiple::Multiple,
        &message::column_names_and_row_values(index_column_names, row_value_getters),
    )
}
