use syn::Path;

/// The reducer of another module that an outbox sends its rows to, from
/// `#[spacetimedb::table(outbox(...))]`.
#[derive(Clone)]
pub struct Outbox {
    /// The path of the receiving reducer as written, such as `warehouse::request_shipment`.
    pub receiver_reducer: Path,
}
