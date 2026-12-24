//! UNSUPPORTED COMBINATION - this file pins a SpacetimeDB limitation, not a SpacetimeDSL
//! bug and not a rule SpacetimeDSL enforces itself.
//!
//! A column typed `Option<T>` carrying a unique index cannot work against SpacetimeDB:
//! `&Option<T>` does not implement `FilterableValue`, so `UniqueColumn::find` rejects it,
//! and `Option<T>` does not implement `Display`, so the error message builder cannot
//! format it. Neither is something SpacetimeDSL can generate its way out of, so this stays
//! a `compile_fail` case.
//!
//! Maintenance note: unlike every other `.stderr` here, this one quotes source lines out
//! of SpacetimeDB's `src/table.rs`, the signature of `UniqueColumn::find` and its bound,
//! and out of the standard library's `Option`, which rustc quotes only where `rust-src`
//! is installed, so `rust-toolchain.toml` names it. `trybuild` drops their versions and
//! line numbers, but a reworded signature changes this file, which therefore churns on
//! SpacetimeDB upgrades: regenerating it with `TRYBUILD=overwrite` is part of that routine.

::spacetimedsl::spacetimedsl!();

pub mod reminder {
    use spacetimedb::Timestamp;

    #[spacetimedsl::dsl(plural_accessor = reminders, method(update = true))]
    #[spacetimedb::table(accessor = reminder, public)]
    pub struct Reminder {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        #[unique]
        #[create_wrapper]
        pub acknowledged_at: Option<Timestamp>,
    }
}

fn main() {}
