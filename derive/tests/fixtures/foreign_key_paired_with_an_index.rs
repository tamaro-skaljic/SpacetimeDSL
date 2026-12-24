//! Covers a `#[unique]` foreign key column paired with an `index(...)` of `#[table]` on it alone.
//!
//! The cascade that the referenced table runs finds the referencing row through the column's
//! name, `owner_id`, not the accessor, `by_owner_id`.

#[spacetimedsl::dsl(plural_accessor = owners, method(update = true))]
#[spacetimedb::table(accessor = owner, public)]
pub struct Owner {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    #[referenced_by(path = self, table = mailbox)]
    id: u64,

    pub name: String,
}

#[spacetimedsl::dsl(plural_accessor = mailboxes, method(update = true))]
#[spacetimedb::table(
    accessor = mailbox,
    index(accessor = by_owner_id, btree(columns = [owner_id])),
    public,
)]
pub struct Mailbox {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[unique]
    #[use_wrapper(OwnerId)]
    #[foreign_key(path = self, table = owner, column = id, on_delete = Delete)]
    pub owner_id: u64,

    pub label: String,
}
