//! What an outbox can't support: a table whose rows **SpacetimeDB** only inserts, sends as calls
//! of a reducer of another module, and deletes once it has delivered them.

use {
    crate::{
        api::dsl::{
            hook::{HookKind, Operation, Timing},
            reference::ReferencingTable,
        },
        internal::{
            DSLData,
            dsl::{
                foreign_key, referenced_by, soft_delete,
                table::{TimestampRole, get_timestamp_role},
            },
            error,
        },
    },
    spacetime_bindings_macro_input::table::{ColumnArgs, OutboxArg},
    syn::Ident,
};

/// Refuses on an outbox, in this order: `singleton`, any method but
/// `method(update = false, delete = false)`, `soft_delete`, the insert hooks, whose place the
/// send hooks take, the foreign keys of its columns, from and to it, and the columns that an
/// update or a soft deletion writes.
pub(crate) fn reject_what_an_outbox_cant_support(
    dsl_data: &DSLData,
    outbox: &OutboxArg,
    table_accessor: &Ident,
    column_args: &ColumnArgs<'_>,
) -> syn::Result<()> {
    if let Some(singleton) = dsl_data.singleton_span {
        return Err(error::singleton_outbox(singleton, table_accessor));
    }

    if dsl_data.update_method != Some(false) || dsl_data.delete_method != Some(false) {
        return Err(error::outbox_with_methods_beyond_insert(
            dsl_data.method_span.unwrap_or(outbox.span),
            table_accessor,
        ));
    }

    if let Some(soft_delete_method) = &dsl_data.soft_delete_method {
        return Err(error::soft_deletable_outbox(
            &soft_delete_method.path,
            table_accessor,
        ));
    }

    for (&kind, &span) in &dsl_data.declared_hook_spans {
        if kind.operation == Operation::Insert {
            return Err(error::insert_hook_on_outbox(
                span,
                timing_word(kind),
                table_accessor,
            ));
        }
    }

    for field in &column_args.fields {
        for attr in field.original_attrs {
            if attr.meta.path() == foreign_key {
                return Err(error::foreign_key_on_outbox(attr, table_accessor));
            }

            if attr.meta.path() == referenced_by {
                let referencing_table = ReferencingTable::try_parse_attribute(attr)?;

                return Err(error::referenced_by_on_outbox(
                    attr,
                    table_accessor,
                    &referencing_table.table_accessor,
                ));
            }
        }

        let column_name = field.ident.expect("a named field has an identifier");

        if let Some(TimestampRole::UpdatedAt) = get_timestamp_role(field)? {
            return Err(error::set_on_update_column_on_outbox(
                column_name,
                table_accessor,
            ));
        }

        if soft_delete::claimed_kind(field)?.is_some() {
            return Err(error::marker_column_on_outbox(column_name, table_accessor));
        }
    }

    Ok(())
}

/// Refuses the send hooks on a table that isn't an outbox, since only an outbox's insert sends.
pub(crate) fn reject_send_hooks(dsl_data: &DSLData) -> syn::Result<()> {
    for (&kind, &span) in &dsl_data.declared_hook_spans {
        if kind.operation == Operation::Send {
            return Err(error::send_hook_on_table_that_is_no_outbox(
                span,
                timing_word(kind),
            ));
        }
    }

    Ok(())
}

/// `before` or `after`, as `#[dsl(hook(...))]` writes the timing of `kind`.
fn timing_word(kind: HookKind) -> &'static str {
    match kind.timing {
        Timing::Before => "before",
        Timing::After => "after",
    }
}
