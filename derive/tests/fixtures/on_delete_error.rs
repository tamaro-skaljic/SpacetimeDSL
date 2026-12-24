//! Covers `on_delete = Error`: deleting a referenced row fails while any row still
//! references it.
//!
//! The four `on_delete_*` fixtures are identical apart from the strategy, so diffing
//! their snapshots against each other shows exactly what the strategy changes.

#[spacetimedsl::dsl(plural_accessor = authors, method(update = true))]
#[spacetimedb::table(accessor = author, public)]
pub struct Author {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper(AuthorId)]
    #[referenced_by(path = self, table = book)]
    id: u64,

    pub name: String,
}

#[spacetimedsl::dsl(plural_accessor = books, method(update = true))]
#[spacetimedb::table(accessor = book, public)]
pub struct Book {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[index(btree)]
    #[use_wrapper(AuthorId)]
    #[foreign_key(path = self, table = author, column = id, on_delete = Error)]
    pub author_id: u64,
}
