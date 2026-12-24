//! A non-singleton table must give its plural accessor, from which the names of the methods
//! that return many rows are built.

::spacetimedsl::spacetimedsl!();

pub mod thing {
    #[spacetimedsl::dsl(method(update = false))]
    #[spacetimedb::table(accessor = thing, public)]
    pub struct Thing {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,
    }
}

fn main() {}
