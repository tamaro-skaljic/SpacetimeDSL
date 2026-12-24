//! Covers a `#[unique]` column paired with an `index(...)` of `#[table]` on it alone, which lets a
//! unique column choose its index algorithm: a hash index here, and a direct index, which
//! SpacetimeDB allows only beside a `#[unique]` or `#[primary_key]`.
//!
//! SpacetimeDB makes the two one unique index, and names its method on the table handle and on a
//! view handle after the column, `email` and `number`, not after the accessor, `by_email` and
//! `by_number`. The generated calls and the names of the DSL methods take the column's name too.

#[spacetimedsl::dsl(plural_accessor = subscribers, method(update = true))]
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

#[spacetimedsl::dsl(plural_accessor = issues, method(update = false))]
#[spacetimedb::table(
    accessor = issue,
    index(accessor = by_number, direct(column = [number])),
    public,
)]
pub struct Issue {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[unique]
    number: u16,
}
