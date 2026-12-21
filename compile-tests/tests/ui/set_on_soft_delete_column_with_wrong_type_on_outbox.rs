//! An outbox's rows are never soft-deleted, so `#[set_on_soft_delete]` is refused on it, also on a
//! column whose type the attribute doesn't take.

::spacetimedsl::spacetimedsl!();

#[path = "../../../examples/test/src/test_receiver/mod.rs"]
mod test_receiver;

pub mod greeting {
    #[spacetimedsl::dsl(
        plural_accessor = greetings,
        method(update = false, delete = false),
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

        #[set_on_soft_delete]
        archived: String,
    }
}

fn main() {}
