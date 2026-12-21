//! Covers an outbox: a table whose rows **SpacetimeDB** sends as calls of a reducer of another
//! module. Its rows are only inserted, so it writes out `method(update = false, delete = false)`,
//! and the insert, its argument and its hooks say send: `send_<accessor>` takes `Send<Table>`,
//! and `hook(before(send))` and `hook(after(send))` run around it.

#[spacetimedsl::dsl(
    plural_accessor = shipment_requests,
    method(update = false, delete = false),
    hook(before(send), after(send)),
)]
#[spacetimedb::table(accessor = shipment_request, outbox(warehouse::request_shipment))]
pub struct ShipmentRequest {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[target]
    warehouse: warehouse::Identity,

    order_id: u64,
}
