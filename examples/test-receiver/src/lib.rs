//! The module that the outboxes of the test module send to.
//!
//! The test module compiles its outboxes against the bindings of this module, in its
//! `test_receiver`, and finds it through `TEST_RECEIVER_IDENTITY` of its `Env`. It's a module of
//! its own, since a module can't send to itself through an outbox, as the guide's "Outboxes"
//! says.

use spacetimedb::{ReducerContext, Table};

/// A greeting that `receive_greeting` accepted, one row per call.
#[spacetimedb::table(accessor = received_greeting, public)]
pub struct ReceivedGreeting {
    #[primary_key]
    #[auto_inc]
    id: u64,

    text: String,
}

/// Records a greeting, and refuses an empty one, so that the sender's `on_result` reducer sees
/// both outcomes.
#[spacetimedb::reducer]
pub fn receive_greeting(ctx: &ReducerContext, text: String) -> Result<(), String> {
    if text.is_empty() {
        return Err("A greeting needs a text!".to_string());
    }

    ctx.db
        .received_greeting()
        .insert(ReceivedGreeting { id: 0, text });

    Ok(())
}

/// A shipment that `request_shipment` accepted, one row per call.
#[spacetimedb::table(accessor = requested_shipment, public)]
pub struct RequestedShipment {
    #[primary_key]
    #[auto_inc]
    id: u64,

    order_id: u64,

    line_number: u32,
}

/// Records a request to ship one line of an order.
#[spacetimedb::reducer]
pub fn request_shipment(ctx: &ReducerContext, order_id: u64, line_number: u32) {
    ctx.db.requested_shipment().insert(RequestedShipment {
        id: 0,
        order_id,
        line_number,
    });
}
