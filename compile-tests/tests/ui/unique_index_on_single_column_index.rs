//! `unique_index(...)` makes an index over several columns unique. SpacetimeDB makes an
//! index over one column unique itself, through `#[unique]` on that column, so naming one is
//! refused with that fix.

::spacetimedsl::spacetimedsl!();

pub mod book {
    #[spacetimedsl::dsl(
        plural_accessor = books,
        method(update = true),
        unique_index(accessor = by_isbn),
    )]
    #[spacetimedb::table(
        accessor = book,
        index(accessor = by_isbn, btree(columns = [isbn])),
        public,
    )]
    pub struct Book {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        pub isbn: String,
    }
}

fn main() {}
