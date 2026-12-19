//! A string that is the accessor of an index over one column which is unique already, such as
//! the primary key's, gets the fix of that index, the removal of the `unique_index`, rather
//! than its accessor to write, which `unique_index` would refuse next.

::spacetimedsl::spacetimedsl!();

pub mod catalog {
    #[spacetimedsl::dsl(
        plural_accessor = entries,
        method(update = true),
        unique_index(accessor = "id"),
    )]
    #[spacetimedb::table(
        accessor = entry,
        index(accessor = shelf_and_position, btree(columns = [shelf_id, position])),
        public,
    )]
    pub struct Entry {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        pub shelf_id: u64,

        pub position: u32,
    }
}

fn main() {}
