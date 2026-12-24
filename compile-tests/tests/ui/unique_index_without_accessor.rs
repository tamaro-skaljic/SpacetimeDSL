//! `unique_index(...)` makes the index whose accessor it gives unique, so it has to give one.

::spacetimedsl::spacetimedsl!();

pub mod seat {
    #[spacetimedsl::dsl(plural_accessor = seats, method(update = true), unique_index())]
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
