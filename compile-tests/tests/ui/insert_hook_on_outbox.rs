//! An outbox's insert is `send_<accessor>`, so its hooks say send, not insert.

::spacetimedsl::spacetimedsl!();

#[path = "../../../examples/test/src/test_receiver/mod.rs"]
mod test_receiver;

pub mod greeting {
    #[spacetimedsl::dsl(
        plural_accessor = greetings,
        method(update = false, delete = false),
        hook(before(insert)),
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
}

fn main() {}
