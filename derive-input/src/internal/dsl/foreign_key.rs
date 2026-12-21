use {
    super::foreign_key,
    crate::{
        api::{
            db::column::SpacetimeDBColumn,
            dsl::foreign_key::{ForeignKey, OnDeleteStrategy},
        },
        internal::{
            column::ColumnTypeKind,
            dsl::{
                accessor::AccessorArgument, on_delete, on_soft_delete, path, referenced_row_method,
                table,
            },
            error,
        },
    },
    spacetime_bindings_macro_input::{
        match_meta, sats::SatsField, sym::column, util::check_duplicate,
    },
    syn::{Attribute, Ident, Meta, Path, meta::ParseNestedMeta},
};

impl ForeignKey {
    pub(crate) fn try_parse(
        has_delete_method: bool,
        is_soft_deletable: bool,
        is_singleton: bool,
        field: &SatsField<'_>,
        spacetimedb_column: &SpacetimeDBColumn,
        column_type_kind: ColumnTypeKind,
        unique_multi_column_index: Option<&AccessorArgument>,
    ) -> syn::Result<Option<ForeignKey>> {
        let mut foreign_key_value = None;

        let has_index =
            spacetimedb_column.is_primary_key || spacetimedb_column.single_column_index.is_some();

        for attr in field.original_attrs {
            if attr.meta.path().ne(&foreign_key) {
                continue;
            }

            // Singletons don't require an index on FK columns
            if !has_index && !is_singleton {
                return Err(error::foreign_key_without_index(attr));
            }

            if foreign_key_value.is_some() {
                return Err(error::multiple_foreign_keys(attr));
            }

            let ForeignKeyArguments {
                path: path_value,
                table_accessor,
                primary_key_column_name,
                on_delete_strategy,
                on_soft_delete_strategy,
                referenced_row_method_argument,
            } = ForeignKeyArguments::try_parse(attr)?;

            if on_delete_strategy.as_ref() == Some(&OnDeleteStrategy::SetZero) {
                // `SetZero` writes the value that references no row: `0` or `Uuid::NIL`.
                if !matches!(
                    column_type_kind,
                    ColumnTypeKind::UnsignedInteger | ColumnTypeKind::UUID
                ) {
                    return Err(error::set_zero_strategy_on_unsupported_type(field.ty));
                }

                // Clearing the column writes `0` or `Uuid::NIL`, which a second cleared row
                // would repeat and a cleared primary key would write the row back under.
                // Making the column public cures none of these, so they are reported before
                // the private-column check which would ask for exactly that.
                if spacetimedb_column.is_primary_key {
                    return Err(error::set_zero_strategy_on_primary_key_column(&attr.meta));
                }

                if spacetimedb_column
                    .single_column_index
                    .as_ref()
                    .is_some_and(|index| index.is_unique)
                {
                    return Err(error::set_zero_strategy_on_unique_column(&attr.meta));
                }

                if let Some(unique_index) = unique_multi_column_index {
                    return Err(
                        error::set_zero_strategy_on_unique_multi_column_index_column(
                            &attr.meta,
                            unique_index,
                        ),
                    );
                }

                if matches!(field.vis, syn::Visibility::Inherited) {
                    return Err(error::set_zero_strategy_on_private_column(&attr.meta));
                }
            }

            if !has_delete_method && on_delete_strategy.as_ref() == Some(&OnDeleteStrategy::Delete)
            {
                return Err(error::delete_strategy_without_delete_method(&attr.meta));
            }

            let uses_soft_delete = on_delete_strategy.as_ref()
                == Some(&OnDeleteStrategy::SoftDelete)
                || on_soft_delete_strategy.as_ref() == Some(&OnDeleteStrategy::SoftDelete);

            if uses_soft_delete && !is_soft_deletable {
                return Err(error::soft_delete_strategy_on_table_not_soft_deletable(
                    &attr.meta,
                ));
            }

            // Where the table adds no such method, the argument would switch off nothing.
            if let Some((argument, _)) = &referenced_row_method_argument {
                if is_singleton {
                    return Err(error::referenced_row_method_on_singleton(argument));
                }

                if spacetimedb_column.is_primary_key {
                    return Err(error::referenced_row_method_on_primary_key_column(argument));
                }
            }

            foreign_key_value = Some(ForeignKey {
                path: path_value,
                table_accessor,
                primary_key_column_name,
                on_delete_strategy,
                on_soft_delete_strategy,
                referenced_row_method: referenced_row_method_argument
                    .is_none_or(|(_, is_generated)| is_generated),
            });
        }

        Ok(foreign_key_value)
    }
}

impl OnDeleteStrategy {
    fn try_parse_for_on_delete(
        meta: &ParseNestedMeta<'_>,
        tokens: &Meta,
    ) -> syn::Result<OnDeleteStrategy> {
        let action_variant: Ident = meta.value()?.parse()?;

        match action_variant.to_string().as_str() {
            "Error" => Ok(OnDeleteStrategy::Error),
            "Delete" => Ok(OnDeleteStrategy::Delete),
            "SoftDelete" => Ok(OnDeleteStrategy::SoftDelete),
            "SetNone" => Err(error::set_none_strategy_not_implemented(tokens)),
            "SetZero" => Ok(OnDeleteStrategy::SetZero),
            "Ignore" => Ok(OnDeleteStrategy::Ignore),
            _ => Err(error::unknown_on_delete_strategy(tokens)),
        }
    }

    /// `on_soft_delete` accepts three of the six strategies. The other three each undo
    /// what a soft deletion is for, so they are rejected by name rather than lumped into
    /// the catch-all: the message can then say which one it is and why.
    fn try_parse_for_on_soft_delete(
        meta: &ParseNestedMeta<'_>,
        tokens: &Meta,
    ) -> syn::Result<OnDeleteStrategy> {
        let action_variant: Ident = meta.value()?.parse()?;

        match action_variant.to_string().as_str() {
            "Error" => Ok(OnDeleteStrategy::Error),
            "SoftDelete" => Ok(OnDeleteStrategy::SoftDelete),
            "Ignore" => Ok(OnDeleteStrategy::Ignore),
            "Delete" => Err(error::delete_strategy_in_on_soft_delete(tokens)),
            "SetZero" => Err(error::set_zero_strategy_in_on_soft_delete(tokens)),
            _ => Err(error::unknown_on_soft_delete_strategy(tokens)),
        }
    }
}

/// The arguments of one `#[foreign_key(...)]` attribute, as written.
pub struct ForeignKeyArguments {
    pub path: Path,

    pub table_accessor: Ident,

    pub primary_key_column_name: Ident,

    pub on_delete_strategy: Option<OnDeleteStrategy>,

    pub on_soft_delete_strategy: Option<OnDeleteStrategy>,

    pub referenced_row_method_argument: Option<(Path, bool)>,
}

impl ForeignKeyArguments {
    /// Parses `attr`, refusing an argument that is unknown, repeated or missing.
    pub fn try_parse(attr: &Attribute) -> syn::Result<ForeignKeyArguments> {
        let mut path_value: Option<Path> = None;

        let mut table_accessor: Option<Ident> = None;

        let mut primary_key_column_name: Option<Ident> = None;

        let mut on_delete_strategy = None;

        let mut on_soft_delete_strategy = None;

        let mut referenced_row_method_argument: Option<(Path, bool)> = None;

        attr.parse_nested_meta(|meta| {
            match_meta!(match meta {
                path => {
                    check_duplicate(&path_value, &meta)?;
                    path_value = Some(meta.value()?.parse()?);
                }
                table => {
                    check_duplicate(&table_accessor, &meta)?;
                    table_accessor = Some(meta.value()?.parse()?);
                }
                column => {
                    check_duplicate(&primary_key_column_name, &meta)?;
                    primary_key_column_name = Some(meta.value()?.parse()?);
                }
                on_delete => {
                    check_duplicate(&on_delete_strategy, &meta)?;
                    on_delete_strategy = Some(OnDeleteStrategy::try_parse_for_on_delete(
                        &meta, &attr.meta,
                    )?);
                }
                on_soft_delete => {
                    check_duplicate(&on_soft_delete_strategy, &meta)?;
                    on_soft_delete_strategy = Some(OnDeleteStrategy::try_parse_for_on_soft_delete(
                        &meta, &attr.meta,
                    )?);
                }
                referenced_row_method => {
                    check_duplicate(&referenced_row_method_argument, &meta)?;
                    let argument = meta.path.clone();
                    let value = meta.value()?.parse::<syn::LitBool>()?.value;
                    referenced_row_method_argument = Some((argument, value));
                }
            });
            Ok(())
        })?;

        Ok(ForeignKeyArguments {
            path: path_value.ok_or_else(|| error::missing_foreign_key_path(&attr.meta))?,
            table_accessor: table_accessor
                .ok_or_else(|| error::missing_foreign_key_table(&attr.meta))?,
            primary_key_column_name: primary_key_column_name
                .ok_or_else(|| error::missing_foreign_key_column(&attr.meta))?,
            on_delete_strategy,
            on_soft_delete_strategy,
            referenced_row_method_argument,
        })
    }
}
