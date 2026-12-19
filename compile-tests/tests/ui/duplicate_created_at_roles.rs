::spacetimedsl::spacetimedsl!();

pub mod record {
#[spacetimedsl::dsl(plural_accessor = records, method(update = true))]
#[spacetimedb::table(accessor = record, public)]
pub struct Record {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    created_at: spacetimedb::Timestamp,

    #[set_on_create]
    started_at: spacetimedb::Timestamp,
}
}

fn main() {}
