//! The module that the outbox of the test module sends to.
//!
//! `./x.sh bindings` writes its bindings into the test module, which its outbox compiles
//! against, and `./x.sh test` publishes it before the test module.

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
