//! An outbox takes no foreign key: a `before(send)` hook checks a row that a message refers
//! to. The `#[referenced_by]` of `note`, which the fix removes too, reports the gate error of the
//! rejected `greeting` table.

::spacetimedsl::spacetimedsl!();

#[path = "../../../examples/test/src/test_receiver/mod.rs"]
mod test_receiver;

pub mod note {
    #[spacetimedsl::dsl(plural_accessor = notes, method(update = false, delete = false))]
    #[spacetimedb::table(accessor = note, public)]
    pub struct Note {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        #[referenced_by(path = crate::greeting, table = greeting)]
        id: u64,

        text: String,
    }
}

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

        #[index(btree)]
        #[foreign_key(path = crate::note, table = note, column = id)]
        note_id: u64,
    }
}

fn main() {}
