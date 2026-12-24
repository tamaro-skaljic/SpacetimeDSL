//! Covers `#[dsl(unique_index(accessor = ...))]` over an `index(accessor = ..., btree(columns = [...]))`
//! of `#[spacetimedb::table]`: the experimental path that also emits the uniqueness check and
//! the experimental-feature warning `IndexShape::of` attaches to a unique multi-column index.

#[spacetimedsl::dsl(
    plural_accessor = seats,
    method(update = true),
    unique_index(accessor = row_and_number),
)]
#[spacetimedb::table(
    accessor = seat,
    index(accessor = row_and_number, btree(columns = [row_id, number])),
    public,
)]
pub struct Seat {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    pub row_id: u64,

    pub number: u32,
}
