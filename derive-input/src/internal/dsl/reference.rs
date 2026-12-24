use {
    super::{path, referenced_by, table},
    crate::{api::dsl::reference::ReferencingTable, internal::error},
    spacetime_bindings_macro_input::{
        match_meta, sats::SatsField, sym::primary_key, util::check_duplicate,
    },
    syn::{Attribute, Ident, Path},
};

impl ReferencingTable {
    pub(crate) fn try_parse(field: &SatsField<'_>) -> syn::Result<Vec<ReferencingTable>> {
        let mut referencing_tables: Vec<ReferencingTable> = vec![];

        let mut is_primary_key = false;
        for attr in field.original_attrs {
            if attr.meta.path().eq(&primary_key) {
                is_primary_key = true;
                break;
            }
        }

        for attr in field.original_attrs {
            if attr.meta.path().ne(&referenced_by) {
                continue;
            }

            if !is_primary_key {
                return Err(error::referenced_by_without_primary_key(attr));
            }

            let referencing_table = ReferencingTable::try_parse_attribute(attr)?;

            // A second attribute naming the same table, whatever path it spells, would repeat
            // the table's pairing import, which does not compile, and its cascade call.
            if referencing_tables.iter().any(|already_named| {
                already_named.table_accessor == referencing_table.table_accessor
            }) {
                return Err(error::repeated_referenced_by(
                    &referencing_table.table_accessor,
                ));
            }

            referencing_tables.push(referencing_table);
        }

        Ok(referencing_tables)
    }

    /// The table that one `#[referenced_by(path = ..., table = ...)]` attribute names.
    pub(crate) fn try_parse_attribute(attr: &Attribute) -> syn::Result<ReferencingTable> {
        let mut path_value: Option<Path> = None;

        let mut table_accessor: Option<Ident> = None;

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
            });

            Ok(())
        })?;

        Ok(ReferencingTable {
            path: path_value.ok_or_else(|| error::missing_referenced_by_path(&attr.meta))?,
            table_accessor: table_accessor
                .ok_or_else(|| error::missing_referenced_by_table(&attr.meta))?,
        })
    }
}
