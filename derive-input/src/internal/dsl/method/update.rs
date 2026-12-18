use {
    super::{
        context::MethodGenerationContext,
        disallow::{self, CheckedRules, GuardedWrite},
        doc,
        index::IndexShape,
        reference_integrity::{
            self, Action, multi_column_index_checks, reference_integrity_checks_on_update,
        },
        relationship_doc,
        upsert::{
            ForeignKeyColumnScope, after_update_hook, before_update_hook_use_and_call,
            rebind_row_as_mutable_after_hook, row_value_getters_for_foreign_key_columns,
            set_singleton_primary_key, set_updated_at_on_update,
        },
    },
    crate::api::{
        dsl::{
            hook::HookKind,
            method::{SpacetimeDSLArg, SpacetimeDSLArgType, SpacetimeDSLMethod},
        },
        runtime,
        rust::visibility::RustVisibility,
    },
    itertools::Itertools,
    proc_macro2::TokenStream,
    quote::{format_ident, quote},
};

/// `update_<table>_by_<index>`: write a row back over the one the index finds.
///
/// Only the primary key gets here. SpacetimeDB puts `update` on the primary key index
/// alone, so the index this takes is always single-column.
pub fn for_update(shape: &IndexShape, context: &MethodGenerationContext) -> SpacetimeDSLMethod {
    let MethodGenerationContext {
        spacetimedb_table,
        spacetimedsl_table,
        internal_columns,
        primary_key_column,
        struct_name,
        singular_table_name,
        primary_key_column_name,
        field_name_for_found_value,
        ..
    } = context;

    let table_handle_method = &shape.table_handle_method;
    let described_as = &shape.described_as;
    let unique_multi_column_index_hint = shape.unique_multi_column_hint;
    let is_singleton_pk = shape.is_singleton_primary_key;

    let method_args = vec![SpacetimeDSLArg {
        is_option: false,
        arg_name: singular_table_name.clone(),
        arg_type: SpacetimeDSLArgType::Normal(quote! { #struct_name }),
    }];

    let multi_column_index_checks = multi_column_index_checks(
        Action::Update,
        singular_table_name,
        field_name_for_found_value,
        spacetimedb_table,
        internal_columns,
        primary_key_column_name,
    );

    let row_value_getters = row_value_getters_for_foreign_key_columns(
        internal_columns,
        ForeignKeyColumnScope::CheckedOnUpdate,
    );

    let on_update_set_current_timestamp = set_updated_at_on_update(
        spacetimedsl_table,
        internal_columns,
        &quote! { self },
        singular_table_name,
    );

    let use_itertools = if !multi_column_index_checks.is_empty() {
        runtime::itertools_import()
    } else {
        TokenStream::default()
    };

    let reference_integrity_checks = reference_integrity_checks_on_update(
        spacetimedb_table,
        internal_columns,
        field_name_for_found_value,
        primary_key_column,
        is_singleton_pk,
    );

    let compares_with_the_stored_row = disallow::compares_with_the_stored_row(internal_columns);

    let let_field_name_for_found_value = if multi_column_index_checks.is_empty()
        && reference_integrity_checks.is_empty()
        && !compares_with_the_stored_row
        && spacetimedsl_table
            .hooks
            .get(HookKind::BEFORE_UPDATE)
            .is_none()
        && spacetimedsl_table
            .hooks
            .get(HookKind::AFTER_UPDATE)
            .is_none()
    {
        TokenStream::default()
    } else {
        quote! {
            let mut #field_name_for_found_value: Option<#struct_name> = None;
        }
    };

    // The found-value prelude has to run before the import, so this site
    // places both itself instead of taking them already joined.
    let (use_before_update_hook_trait, before_update_hook_call) = before_update_hook_use_and_call(
        spacetimedsl_table,
        singular_table_name,
        field_name_for_found_value,
    );

    let rebind_row_as_mutable = rebind_row_as_mutable_after_hook(
        singular_table_name,
        &before_update_hook_call,
        &[&on_update_set_current_timestamp],
    );

    let after_update_hook = after_update_hook(
        spacetimedsl_table,
        singular_table_name,
        field_name_for_found_value,
    );

    // Both update hooks receive the stored row, so it is looked up before the write whenever
    // either of them runs.
    let look_up_the_stored_row_for_the_hooks =
        match before_update_hook_call.is_empty() && after_update_hook.is_empty() {
            true => TokenStream::default(),
            false => reference_integrity::look_up_the_stored_row(
                singular_table_name,
                field_name_for_found_value,
                primary_key_column,
                is_singleton_pk,
            ),
        };

    let set_singleton_id_to_zero = match is_singleton_pk {
        false => TokenStream::default(),
        true => set_singleton_primary_key(singular_table_name),
    };

    // The check skips a private column, which has no setter and cannot change.
    let columns_with_a_setter = internal_columns
        .iter()
        .filter(|internal_column| {
            !matches!(
                internal_column.rust_field_visibility,
                RustVisibility::Private
            )
        })
        .collect_vec();

    let look_up_the_stored_row = match compares_with_the_stored_row {
        false => TokenStream::default(),
        true => {
            let look_up = reference_integrity::look_up_the_stored_row(
                singular_table_name,
                field_name_for_found_value,
                primary_key_column,
                is_singleton_pk,
            );
            let stored_row = reference_integrity::stored_row(field_name_for_found_value);

            quote! {
                #look_up
                let stored_row = #stored_row;
            }
        }
    };

    let row = quote! { #singular_table_name };
    let disallow_checks = disallow::checks(
        context,
        &GuardedWrite::Update {
            row_key: disallow::row_key(context, &row),
            stored_row: quote! { stored_row },
        },
        &row,
        disallow::return_the_error,
    );

    SpacetimeDSLMethod {
        doc_comment: doc::paragraphs([
            match is_singleton_pk {
                true => format!(
                    "Try to update the `{struct_name}` row of the singleton `{singular_table_name}` table."
                ),
                false => format!(
                    "{unique_multi_column_index_hint}\n\nTry to update a `{struct_name}` row of the `{singular_table_name}` table {described_as}."
                ),
            },
            disallow::section(internal_columns, CheckedRules::Overwrite),
            relationship_doc::reference_checks(
                "Fails with `ReferenceIntegrityViolation` unless each of these columns references a row whenever its value changes:",
                &columns_with_a_setter,
            ),
        ]),
        method_name: match is_singleton_pk {
            true => format_ident!("update_{singular_table_name}"),
            false => format_ident!("update_{singular_table_name}_by_{table_handle_method}"),
        },
        method_args,
        return_type: runtime::error_result_type(struct_name),
        method_impl: quote! {
            #use_itertools

            let mut #singular_table_name = #singular_table_name;
            #set_singleton_id_to_zero

            #let_field_name_for_found_value

            #(#multi_column_index_checks)*

            #(#row_value_getters)*
            #(#reference_integrity_checks)*

            #look_up_the_stored_row_for_the_hooks
            #use_before_update_hook_trait
            #before_update_hook_call

            #look_up_the_stored_row
            #disallow_checks

            #rebind_row_as_mutable
            #on_update_set_current_timestamp

            // FIXME: https://github.com/tamaro-skaljic/SpacetimeDSL/issues/60 try_update instead of update and on error return Err(crate::spacetimedsl::error::SpacetimeDSLError);
            let #singular_table_name = self
                .db()
                .#singular_table_name()
                .#table_handle_method()
                .update(#singular_table_name);

            #after_update_hook

            Ok(#singular_table_name)
        },
        // Updating writes the row.
        read_context_compatible: false,
    }
}
