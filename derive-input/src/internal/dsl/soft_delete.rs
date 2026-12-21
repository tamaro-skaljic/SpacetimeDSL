//! Which column a soft deletion writes, and the rules that column obeys.
//!
//! A column claims the marker role by its name or by carrying `#[set_on_soft_delete]`, and
//! the claim fixes its type. The role and the `method(soft_delete)` flag imply each other,
//! so this module rejects either one without the other and every generator afterwards
//! reads one `Option`.

use {
    crate::{
        api::dsl::{
            soft_delete::{SoftDeleteMarker, SoftDeleteMarkerKind},
            table::SingletonKind,
        },
        internal::{column::ColumnTypeKind, dsl::column_role, error},
    },
    proc_macro2::TokenStream,
    quote::{ToTokens, format_ident, quote},
    spacetime_bindings_macro_input::{sats::SatsField, table::ColumnArgs},
    syn::{LitBool, Path, Type},
};

/// `soft_delete = <bool>` exactly as written in `#[dsl(method(..))]`, kept whole so a
/// diagnostic can underline all of it rather than the struct it sits on.
pub struct SoftDeleteMethodArgument {
    pub path: Path,
    pub value: LitBool,
}

impl SoftDeleteMethodArgument {
    pub fn is_enabled(&self) -> bool {
        self.value.value
    }
}

impl ToTokens for SoftDeleteMethodArgument {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let SoftDeleteMethodArgument { path, value } = self;

        tokens.extend(quote! { #path = #value });
    }
}

pub fn try_parse(
    soft_delete_method: Option<&SoftDeleteMethodArgument>,
    singleton: Option<SingletonKind>,
    column_args: &ColumnArgs<'_>,
) -> syn::Result<Option<SoftDeleteMarker>> {
    let enabling_argument = soft_delete_method.filter(|argument| argument.is_enabled());

    if singleton.is_some() {
        reject_soft_deletion_on_singleton(enabling_argument, column_args)?;
    }

    let is_soft_deletable = enabling_argument.is_some();

    let mut marker: Option<SoftDeleteMarker> = None;

    for field in &column_args.fields {
        let kind = match claimed_kind(field)? {
            None => continue,
            Some(kind) => kind,
        };

        let column_name = field.name.as_ref().expect("should have a name");
        let field_identifier = field.ident.expect("a named field has an identifier");

        // Rejected here rather than after the loop, so the message can underline the
        // column. A `SoftDeleteMarker` carries a synthesized `Ident` whose span is the
        // call site, which would point at the `#[dsl(..)]` attribute instead.
        if !is_soft_deletable {
            return Err(error::marker_column_on_table_not_soft_deletable(
                field_identifier,
            ));
        }

        if !type_fits(kind, field.ty) {
            return Err(error::marker_column_type_mismatch(field.ty, kind));
        }

        if marker.is_some() {
            return Err(error::multiple_marker_columns(field_identifier));
        }

        if !matches!(field.vis, syn::Visibility::Inherited) {
            return Err(error::marker_column_not_private(field.vis));
        }

        marker = Some(SoftDeleteMarker {
            column_name: format_ident!("{column_name}"),
            kind,
        });
    }

    if let Some(enabling_argument) = enabling_argument
        && marker.is_none()
    {
        return Err(error::soft_delete_method_without_marker_column(
            enabling_argument,
        ));
    }

    Ok(marker)
}

/// A singleton is never soft-deletable, neither by the flag nor by a marker column.
///
/// Each message names everything its fix has to remove, so following it leaves nothing
/// behind for another soft-delete rejection to find.
fn reject_soft_deletion_on_singleton(
    enabling_argument: Option<&SoftDeleteMethodArgument>,
    column_args: &ColumnArgs<'_>,
) -> syn::Result<()> {
    // `claimed_kind` fails for a `#[set_on_soft_delete]` column of the wrong type, which
    // claims the role all the same.
    let marker_column = column_args
        .fields
        .iter()
        .find(|field| !matches!(claimed_kind(field), Ok(None)))
        .map(|field| {
            (
                field.ident.expect("a named field has an identifier"),
                field.name.as_ref().expect("should have a name"),
            )
        });

    match (enabling_argument, marker_column) {
        (None, None) => Ok(()),
        (Some(enabling_argument), None) => {
            Err(error::soft_delete_method_on_singleton(enabling_argument))
        }
        (Some(enabling_argument), Some((_, marker_column_name))) => {
            Err(error::soft_delete_method_with_marker_column_on_singleton(
                enabling_argument,
                marker_column_name,
            ))
        }
        (None, Some((marker_column_identifier, marker_column_name))) => Err(
            error::marker_column_on_singleton(marker_column_identifier, marker_column_name),
        ),
    }
}

/// Which role a column's name or attribute claims, if any.
pub(crate) fn claimed_kind(field: &SatsField<'_>) -> syn::Result<Option<SoftDeleteMarkerKind>> {
    let column_name = field.name.as_ref().expect("should have a name");

    let has_attribute = field
        .original_attrs
        .iter()
        .any(|attribute| attribute.path() == super::set_on_soft_delete);

    let claims_flag = column_role::claims(&column_role::SOFT_DELETE_FLAG_COLUMN_NAMES, column_name);
    let claims_timestamp = column_role::claims(
        &column_role::SOFT_DELETE_TIMESTAMP_COLUMN_NAMES,
        column_name,
    );

    if claims_flag {
        return Ok(Some(SoftDeleteMarkerKind::Flag));
    }

    if claims_timestamp {
        return Ok(Some(SoftDeleteMarkerKind::Timestamp));
    }

    if !has_attribute {
        return Ok(None);
    }

    // The attribute names no shape, so the column's type picks one.

    if type_fits(SoftDeleteMarkerKind::Flag, field.ty) {
        return Ok(Some(SoftDeleteMarkerKind::Flag));
    }

    if type_fits(SoftDeleteMarkerKind::Timestamp, field.ty) {
        return Ok(Some(SoftDeleteMarkerKind::Timestamp));
    }

    Err(error::set_on_soft_delete_column_type_mismatch(field.ty))
}

fn type_fits(kind: SoftDeleteMarkerKind, field_type: &Type) -> bool {
    match kind {
        SoftDeleteMarkerKind::Flag => ColumnTypeKind::of_type(field_type) == ColumnTypeKind::Bool,
        SoftDeleteMarkerKind::Timestamp => {
            ColumnTypeKind::of_option_argument_of_type(field_type)
                == Some(ColumnTypeKind::Timestamp)
        }
    }
}
