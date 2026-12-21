//! Only an outbox's insert sends, so another table's hooks say insert, not send.

::spacetimedsl::spacetimedsl!();

pub mod note {
    #[spacetimedsl::dsl(
        plural_accessor = notes,
        method(update = false, delete = false),
        hook(before(send)),
    )]
    #[spacetimedb::table(accessor = note, public)]
    pub struct Note {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        text: String,
    }
}

fn main() {}
