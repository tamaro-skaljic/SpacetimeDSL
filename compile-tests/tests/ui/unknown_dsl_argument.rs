//! An argument which `#[dsl]` doesn't know is refused with the list of those it knows, which
//! names `plural_accessor` rather than its deprecated form `plural_name`.

::spacetimedsl::spacetimedsl!();

pub mod account {
    #[spacetimedsl::dsl(plural = accounts, method(update = false))]
    #[spacetimedb::table(accessor = account, public)]
    pub struct Account {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,
    }
}

fn main() {}
