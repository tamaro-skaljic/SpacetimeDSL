//! An index over one `#[unique]` column is unique already, so `unique_index(...)` naming it
//! says nothing, and is refused with the fix to remove it.

::spacetimedsl::spacetimedsl!();

pub mod subscriber {
    #[spacetimedsl::dsl(
        plural_accessor = subscribers,
        method(update = true),
        unique_index(accessor = by_email),
    )]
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
}

fn main() {}
