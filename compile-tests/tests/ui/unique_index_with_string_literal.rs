//! `unique_index(accessor = ...)` takes the accessor of an index, an identifier, rather than
//! its canonical name, which `name = "..."` in `index(...)` gives. The refusal names the
//! accessor of the index whose canonical name the string is.

::spacetimedsl::spacetimedsl!();

pub mod seat {
    #[spacetimedsl::dsl(
        plural_accessor = seats,
        method(update = true),
        unique_index(accessor = "seat_by_row_and_number"),
    )]
    #[spacetimedb::table(
        accessor = seat,
        index(accessor = row_and_number, name = "seat_by_row_and_number", btree(columns = [row_id, number])),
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
