//! An outbox's insert is `send_greeting`, so its after hook says send, not insert.
//! The hook function that the fix needs stands in the fixture.

::spacetimedsl::spacetimedsl!();

#[path = "../../../examples/test/src/test_receiver/mod.rs"]
mod test_receiver;

pub mod greeting {
    #[spacetimedsl::dsl(
        plural_accessor = greetings,
        method(update = false, delete = false),
        hook(after(insert)),
    )]
    #[spacetimedb::table(accessor = greeting, outbox(crate::test_receiver::receive_greeting))]
    pub struct Greeting {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        #[target]
        receiver: crate::test_receiver::Identity,

        text: String,
    }

    use crate::spacetimedsl::prelude::*;

    #[spacetimedsl::hook]
    fn after_greeting_send(
        _dsl: &DSL<'_, T>,
        _greeting: &Greeting,
    ) -> Result<(), SpacetimeDSLError> {
        Ok(())
    }
}

fn main() {}
