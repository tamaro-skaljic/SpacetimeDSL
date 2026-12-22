use {
    crate::api::db::{function::ScheduledFunction, index::Index, outbox::Outbox},
    syn::Ident,
};

/// What `#[spacetimedb::table]` declares for the struct.
///
/// It leaves out what no crate building on it needs yet, such as `cache_policy` and the canonical
/// names of the table and its indices, since each public field joins the semver contract of this
/// crate's API.
#[derive(Clone)]
pub struct SpacetimeDBTable {
    /// The `accessor` of the table, such as `entity`.
    pub accessor: Ident,
    /// Whether clients can read the table.
    pub visibility: SpacetimeDBTableVisibility,
    /// The indices which cover more than one column, in declaration order. An index covering
    /// one column is held by that column's `SpacetimeDBColumn::single_column_index` instead.
    pub multi_column_indices: Vec<Index>,
    /// `Some` for a table with `scheduled(...)`.
    pub scheduled_function: Option<ScheduledFunction>,
    /// `Some` for a table with `outbox(...)`, whose rows **SpacetimeDB** sends as calls of a
    /// reducer of another module. Its insert is `send_<accessor>`, which takes `Send<Table>`.
    pub outbox: Option<Outbox>,
}

/// Whether clients can read the table.
#[derive(Clone)]
pub enum SpacetimeDBTableVisibility {
    /// The table carries `public`.
    Public,
    /// The table carries `private`, or neither.
    Private,
}
