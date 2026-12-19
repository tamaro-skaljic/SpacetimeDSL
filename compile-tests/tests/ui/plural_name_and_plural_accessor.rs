//! `plural_accessor` and its deprecated form `plural_name` give the same accessor, so a
//! `#[dsl]` which gives both says it twice, and the deprecated one has to go, wherever it
//! stands.

::spacetimedsl::spacetimedsl!();

pub mod account {
    #[spacetimedsl::dsl(plural_name = accounts, plural_accessor = accounts, method(update = false))]
    #[spacetimedb::table(accessor = account, public)]
    pub struct Account {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,
    }
}

fn main() {}
