use {
    crate::api::db::{
        function::ScheduledFunction,
        index::{Index, IndexType},
        outbox::Outbox,
        table::{SpacetimeDBTable, SpacetimeDBTableVisibility},
    },
    spacetime_bindings_macro_input::table::{
        IndexArg, IndexType as SpacetimeIndexType, OutboxArg, ScheduledArg, TableAccess, TableArgs,
    },
    std::collections::BTreeSet,
    syn::{Ident, ext::IdentExt},
};

impl SpacetimeDBTable {
    /// Assembles the table from what `#[table]` declares and the index assignment
    /// `internal::table` computed: `multi_column_indices` are the indices no column claimed,
    /// in declaration order, and a multi-column index named in `dsl_unique_index_names` is
    /// unique.
    pub(crate) fn map(
        table: &TableArgs,
        multi_column_indices: Vec<Index>,
        dsl_unique_index_names: &BTreeSet<Ident>,
    ) -> SpacetimeDBTable {
        let accessor = table.accessor.unraw();
        let visibility = SpacetimeDBTableVisibility::map(&table.access);
        let scheduled_function = table.scheduled.as_ref().map(ScheduledFunction::map);
        let outbox = table.outbox.as_ref().map(Outbox::map);

        let multi_column_indices = multi_column_indices
            .into_iter()
            .map(|index| Index {
                is_unique: index.is_unique || dsl_unique_index_names.contains(&index.accessor),
                ..index
            })
            .collect();

        SpacetimeDBTable {
            accessor,
            visibility,
            multi_column_indices,
            scheduled_function,
            outbox,
        }
    }
}

impl SpacetimeDBTableVisibility {
    fn map(access: &Option<TableAccess>) -> SpacetimeDBTableVisibility {
        match &access {
            Some(a) => match a {
                TableAccess::Public(_) => SpacetimeDBTableVisibility::Public,
                TableAccess::Private(_) => SpacetimeDBTableVisibility::Private,
            },
            None => SpacetimeDBTableVisibility::Private,
        }
    }
}

impl Index {
    /// Maps an index once `ColumnArgs::parse` has paired it with `#[unique]` and `#[primary_key]`,
    /// which `IndexArg::table_handle_method` needs.
    pub(crate) fn map(index: &IndexArg) -> Index {
        let accessor = index.accessor.clone();
        let table_handle_method = index.table_handle_method().clone();
        let is_unique = index.is_unique;
        let r#type = match &index.kind {
            SpacetimeIndexType::Direct { column } => {
                let column = column.clone();
                IndexType::Direct { column }
            }

            SpacetimeIndexType::Hash { columns } => {
                let columns: Vec<Ident> = columns.to_vec();

                match columns.len() {
                    1 => IndexType::HashSingleColumn {
                        column: columns.first().expect("column 0 should exist").clone(),
                    },
                    _ => IndexType::HashMultiColumn { columns },
                }
            }
            SpacetimeIndexType::BTree { columns } => {
                let columns: Vec<Ident> = columns.to_vec();

                match columns.len() {
                    1 => IndexType::BTreeSingleColumn {
                        column: columns.first().expect("column 0 should exist").clone(),
                    },
                    _ => IndexType::BTreeMultiColumn { columns },
                }
            }
        };

        Index {
            accessor,
            table_handle_method,
            is_unique,
            index_type: r#type,
        }
    }
}

impl ScheduledFunction {
    fn map(scheduled: &ScheduledArg) -> ScheduledFunction {
        ScheduledFunction {
            function_path: scheduled.reducer_or_procedure.clone(),
        }
    }
}

impl Outbox {
    fn map(outbox: &OutboxArg) -> Outbox {
        Outbox {
            receiver_reducer: outbox.receiver_reducer.clone(),
        }
    }
}
