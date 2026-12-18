//! Covers a `#[primary_key]` paired with an `index(...)` of `#[table]` on it alone, here a hash
//! index.
//!
//! Every call of the primary key's index takes the column's name, `id`, not the accessor,
//! `by_id`, as the update and the soft deletion always did, and so do the names of the DSL
//! methods: the wrapper's lookup of the referenced row calls `get_delivery_by_id`. The
//! referenced table only gives the foreign key something to reference.

#[spacetimedsl::dsl(plural_name = recipients, method(update = true))]
#[spacetimedb::table(accessor = recipient, public)]
pub struct Recipient {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    #[referenced_by(path = self, table = delivery)]
    id: u64,

    pub address: String,
}

#[spacetimedsl::dsl(plural_name = deliveries, method(update = true, delete = true, soft_delete = true))]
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
