//! SpacetimeDB deletes an outbox's rows once it has delivered them, outside SpacetimeDSL, so no
//! foreign key can reference one. The refusal is one of its own, rather than the one that asks
//! for a `#[referenced_by]`, which an outbox refuses.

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
    }
}

pub mod reply {
    #[spacetimedsl::dsl(plural_accessor = replies, method(update = false, delete = false))]
    #[spacetimedb::table(accessor = reply, public)]
    pub struct Reply {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        #[index(btree)]
        #[use_wrapper(crate::greeting::GreetingId)]
        #[foreign_key(path = crate::greeting, table = greeting, column = id)]
        greeting_id: u64,
    }
}

fn main() {}
