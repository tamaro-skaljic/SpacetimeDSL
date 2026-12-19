::spacetimedsl::spacetimedsl!();

pub mod item {
    #[spacetimedsl::dsl(plural_accessor = items, method(update = true))]
    #[spacetimedb::table(accessor = item, public)]
    pub struct Item {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        #[creation_default(spacetimedb::Uuid::NIL)]
        #[disallow(zero)]
        pub serial: spacetimedb::Uuid,
    }
}

fn main() {}
