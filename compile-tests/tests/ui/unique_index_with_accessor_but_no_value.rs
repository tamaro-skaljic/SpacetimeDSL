//! `unique_index(accessor = )` is what a declaration looks like while its accessor is being
//! typed, so the refusal underlines where the accessor is missing rather than the whole
//! attribute.

::spacetimedsl::spacetimedsl!();

pub mod seat {
    #[spacetimedsl::dsl(
        plural_accessor = seats,
        method(update = true),
        unique_index(accessor = ),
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
