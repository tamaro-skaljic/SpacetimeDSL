//! An outbox's rows are never updated, so none of its columns takes the `set_on_update` role,
//! which a column named `modified_at` claims.

::spacetimedsl::spacetimedsl!();

#[path = "../../../examples/test/src/test_receiver/mod.rs"]
mod test_receiver;

pub mod greeting {
    #[spacetimedsl::dsl(plural_accessor = greetings, method(update = false, delete = false))]
    #[spacetimedb::table(accessor = greeting, outbox(crate::test_receiver::receive_greeting))]
    pub struct Greeting {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        #[target]
        receiver: crate::test_receiver::Identity,

        text: String,

        modified_at: spacetimedb::Timestamp,
    }
}

fn main() {}
