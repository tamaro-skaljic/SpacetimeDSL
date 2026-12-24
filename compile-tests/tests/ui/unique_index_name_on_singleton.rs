//! As `unique_index_on_singleton.rs`, with the deprecated form `unique_index(name = ...)`,
//! which the refusal names the way the declaration writes it.

::spacetimedsl::spacetimedsl!();

pub mod configuration {
    #[spacetimedsl::dsl(
        singleton,
        method(update = true),
        unique_index(name = world_name_and_seed),
    )]
    #[spacetimedb::table(accessor = configuration, public)]
    pub struct Configuration {
        pub world_name: String,

        pub seed: u64,
    }
}

fn main() {}
