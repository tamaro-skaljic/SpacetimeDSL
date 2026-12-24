//! A string that is the accessor of an index over several columns is refused as any string
//! is, with that accessor to write as an identifier: the declaration most likely quoted it by
//! mistake.

::spacetimedsl::spacetimedsl!();

pub mod catalog {
    #[spacetimedsl::dsl(
        plural_accessor = entries,
        method(update = true),
        unique_index(accessor = "shelf_and_position"),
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
