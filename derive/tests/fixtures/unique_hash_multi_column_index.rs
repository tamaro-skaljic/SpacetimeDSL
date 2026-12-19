//! Covers `#[dsl(unique_index(accessor = ...))]` over an `index(accessor = ..., hash(columns = [...]))`
//! of `#[spacetimedb::table]`, beside one over a B-tree index: each gets the uniqueness check,
//! its error and the experimental-feature warning that `IndexShape::of` attaches to a unique
//! multi-column index.

#[spacetimedsl::dsl(
    plural_accessor = lessons,
    method(update = true),
    unique_index(accessor = room_and_period),
    unique_index(accessor = teacher_and_period),
)]
#[spacetimedb::table(
    accessor = lesson,
    index(accessor = room_and_period, hash(columns = [room_number, period])),
    index(accessor = teacher_and_period, btree(columns = [teacher_id, period])),
    public,
)]
pub struct Lesson {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    pub room_number: u32,

    pub teacher_id: u64,

    pub period: u8,
}
