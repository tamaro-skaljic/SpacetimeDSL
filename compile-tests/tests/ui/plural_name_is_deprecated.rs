//! `plural_name` is the deprecated form of `plural_accessor`, so each use gets a deprecation
//! warning at its key, which names its replacement, and the warnings of two tables of one
//! module don't collide. `deny(deprecated)` turns each warning into an error, which pins it.

#![deny(deprecated)]

::spacetimedsl::spacetimedsl!();

pub mod ledger {
    #[spacetimedsl::dsl(plural_name = accounts, method(update = false))]
    #[spacetimedb::table(accessor = account, public)]
    pub struct Account {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,
    }

    #[spacetimedsl::dsl(plural_name = invoices, method(update = false))]
    #[spacetimedb::table(accessor = invoice, public)]
    pub struct Invoice {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,
    }
}

fn main() {}
