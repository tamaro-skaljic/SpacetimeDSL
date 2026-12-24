//! Covers the deprecated forms `plural_name = ...` and `unique_index(name = ...)`. `Seat` is
//! the `Seat` of `unique_multi_column_index.rs` in the deprecated forms: its `table.snap`
//! holds a deprecation warning at each deprecated key, which names its replacement, and its
//! other snapshots equal those of `unique_multi_column_index.rs`, since both forms generate
//! the same methods.

#[spacetimedsl::dsl(
    plural_name = seats,
    method(update = true),
    unique_index(name = row_and_number),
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
