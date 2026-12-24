//! Covers an outbox: a table whose rows **SpacetimeDB** sends as calls of a reducer of another
//! module. Its rows are only inserted, so it writes out `method(update = false, delete = false)`,
//! and the insert, its argument and its hooks say send: `send_<accessor>` takes `Send<Table>`,
//! and `hook(before(send))` and `hook(after(send))` run around it. The checks of a `#[disallow]`
//! rule and of a unique multi-column index run on `send_<accessor>` and say send, and
//! `#[param(name = ...)]` passes through to the receiving reducer.

#[spacetimedsl::dsl(
    plural_accessor = shipment_requests,
    method(update = false, delete = false),
    unique_index(accessor = order_and_line),
    hook(before(send), after(send)),
)]
#[spacetimedb::table(
    accessor = shipment_request,
    outbox(warehouse::request_shipment),
    index(accessor = order_and_line, btree(columns = [order_id, line])),
)]
pub struct ShipmentRequest {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[target]
    warehouse: warehouse::Identity,

    #[disallow(zero)]
    order_id: u64,

    #[param(name = line_number)]
    line: u32,
}
