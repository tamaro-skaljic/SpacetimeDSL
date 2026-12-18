//! Covers a `#[unique]` column paired with an `index(...)` of `#[table]` on it alone, the shape of
//! [#174](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/174), which lets a unique column
//! choose its index algorithm.
//!
//! SpacetimeDB makes the two one unique index, and names its method on the table handle and on a
//! view handle after the column, `email`, not after the accessor, `by_email`. The generated calls
//! and the names of the DSL methods take the column's name too.

#[spacetimedsl::dsl(plural_name = subscribers, method(update = true))]
#[spacetimedb::table(
    accessor = subscriber,
    index(accessor = by_email, hash(columns = [email])),
    public,
)]
pub struct Subscriber {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[unique]
    pub email: String,
}
