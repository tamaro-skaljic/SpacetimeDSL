//! `accessor` and its deprecated form `name` give the same accessor, so a `unique_index(...)`
//! which gives both says it twice, and the deprecated one has to go, wherever it stands.

::spacetimedsl::spacetimedsl!();

pub mod seat {
    #[spacetimedsl::dsl(
        plural_accessor = seats,
        method(update = true),
        unique_index(accessor = row_and_number, name = row_and_number),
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
