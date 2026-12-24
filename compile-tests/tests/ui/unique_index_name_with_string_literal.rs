//! The deprecated `unique_index(name = ...)` takes an accessor too, not a string, and a string
//! that is neither an index's canonical name nor its accessor gets the accessors of the
//! table's indices.

::spacetimedsl::spacetimedsl!();

pub mod seat {
    #[spacetimedsl::dsl(
        plural_accessor = seats,
        method(update = true),
        unique_index(name = "unique_seats"),
    )]
    #[spacetimedb::table(
        accessor = seat,
        index(accessor = row_and_number, btree(columns = [row_id, number])),
        public,
    )]
    pub struct Seat {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        pub row_id: u64,

        pub number: u32,
    }
}

fn main() {}
