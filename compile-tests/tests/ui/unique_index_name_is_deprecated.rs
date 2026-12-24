//! `unique_index(name = ...)` is the deprecated form of `unique_index(accessor = ...)`, so each
//! use gets a deprecation warning at its key, which names its replacement: two of one table
//! don't collide, and the `accessor` form beside them gets none. `deny(deprecated)` turns
//! each warning into an error, which pins it.

#![deny(deprecated)]

::spacetimedsl::spacetimedsl!();

pub mod seat {
    #[spacetimedsl::dsl(
        plural_accessor = seats,
        method(update = true),
        unique_index(name = row_and_number),
        unique_index(name = venue_and_label),
        unique_index(accessor = venue_and_position),
    )]
    #[spacetimedb::table(
        accessor = seat,
        index(accessor = row_and_number, btree(columns = [row_id, number])),
        index(accessor = venue_and_label, btree(columns = [venue_id, label])),
        index(accessor = venue_and_position, btree(columns = [venue_id, position])),
        public,
    )]
    pub struct Seat {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        pub row_id: u64,

        pub number: u32,

        pub venue_id: u64,

        pub label: String,

        pub position: u32,
    }
}

fn main() {}
