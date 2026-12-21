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

    use crate::spacetimedsl::prelude::*;

    #[spacetimedsl::hook]
    fn before_note_insert(
        _dsl: &DSL<'_, T>,
        create_request: CreateNote,
    ) -> Result<CreateNote, SpacetimeDSLError> {
        Ok(create_request)
    }
}

fn main() {}
