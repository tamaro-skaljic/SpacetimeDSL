use syn::Path;

/// What `outbox(...)` of `#[spacetimedb::table]` declares: that the table is an outbox, which
/// sends its rows to a reducer of another module.
///
/// SpacetimeDSL does not read the reducer itself; it is kept for crates building on this one.
#[derive(Clone)]
pub struct Outbox {
    /// The path of the receiving reducer as written, such as `warehouse::request_shipment`.
    pub receiver_reducer: Path,
}
