//! Covers a `#[primary_key]` paired with an `index(...)` of `#[table]` on it alone, on a table
//! that is referenced and on one that references it, soft-deletes and updates.
//!
//! Every call of the primary key's index takes the column's name, `id`, not the accessor,
//! `by_id`, and so do the names of the DSL methods: the wrapper's lookup of the referenced row
//! calls `get_delivery_by_id`.

#[spacetimedsl::dsl(plural_accessor = recipients, method(update = true))]
#[spacetimedb::table(
    accessor = recipient,
    index(accessor = by_id, btree(columns = [id])),
    public,
)]
pub struct Recipient {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    #[referenced_by(path = self, table = delivery)]
    id: u64,

    pub address: String,
}

#[spacetimedsl::dsl(plural_accessor = deliveries, method(update = true, delete = true, soft_delete = true))]
#[spacetimedb::table(
    accessor = delivery,
    index(accessor = by_id, hash(columns = [id])),
    public,
)]
pub struct Delivery {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[index(btree)]
    #[use_wrapper(RecipientId)]
    #[foreign_key(path = self, table = recipient, column = id, on_delete = Delete)]
    pub recipient_id: u64,

    deleted: bool,
}
