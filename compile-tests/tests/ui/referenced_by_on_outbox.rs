//! SpacetimeDB deletes an outbox's rows once it has delivered them, outside SpacetimeDSL, so no
//! foreign key can reference one, and its `#[referenced_by]` is refused.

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
        #[referenced_by(path = crate::reply, table = reply)]
        id: u64,

        #[target]
        receiver: crate::test_receiver::Identity,

        text: String,
    }
}

fn main() {}
