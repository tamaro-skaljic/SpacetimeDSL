//! A singleton holds exactly one row, so its generated methods are singular and take
//! their name from the table accessor. A `plural_name` would have nothing to name.
//!
//! `plural_name` is the deprecated form of `plural_accessor`, and the diagnostic names it the
//! way the declaration writes it.

::spacetimedsl::spacetimedsl!();

pub mod configuration {
    #[spacetimedsl::dsl(singleton, plural_name = configurations, method(update = true))]
    #[spacetimedb::table(accessor = configuration, public)]
    pub struct Configuration {
        pub world_name: String,
    }
}

fn main() {}
