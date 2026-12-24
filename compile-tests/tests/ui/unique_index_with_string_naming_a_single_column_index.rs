//! A string that is the canonical name of an index over one column gets the fix of that
//! index, `#[unique]` on its column, rather than its accessor to write, which `unique_index`
//! would refuse next.

::spacetimedsl::spacetimedsl!();

pub mod catalog {
    #[spacetimedsl::dsl(
        plural_accessor = entries,
        method(update = true),
        unique_index(accessor = "entry_isbn_idx"),
    )]
    #[spacetimedb::table(
        accessor = entry,
        index(accessor = by_isbn, name = "entry_isbn_idx", btree(columns = [isbn])),
        public,
    )]
    pub struct Entry {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        pub isbn: String,
    }
}

fn main() {}
