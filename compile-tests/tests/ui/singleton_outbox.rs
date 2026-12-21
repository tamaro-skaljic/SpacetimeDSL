//! An outbox's rows are messages, so it can't be a singleton. It declares no key, since a
//! singleton brings its own, and a second one is refused before. SpacetimeDB's table macro then
//! refuses the struct, which the rejected `#[dsl]` still emits, for its missing key.

::spacetimedsl::spacetimedsl!();

#[path = "../../../examples/test/src/test_receiver/mod.rs"]
mod test_receiver;

pub mod greeting {
    #[spacetimedsl::dsl(
        singleton,
        method(update = false, delete = false),
    )]
    #[spacetimedb::table(accessor = greeting, outbox(crate::test_receiver::receive_greeting))]
    pub struct Greeting {
        #[target]
        receiver: crate::test_receiver::Identity,

        text: String,
    }
}

fn main() {}
