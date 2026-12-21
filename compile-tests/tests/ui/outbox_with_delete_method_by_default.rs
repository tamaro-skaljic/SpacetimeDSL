//! An outbox's rows are only inserted, so leaving `delete` to its default, `true`, is
//! refused, rather than failing inside the expansion.

::spacetimedsl::spacetimedsl!();

#[path = "../../../examples/test/src/test_receiver/mod.rs"]
mod test_receiver;

pub mod greeting {
    #[spacetimedsl::dsl(
        plural_accessor = greetings,
        method(update = false),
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
