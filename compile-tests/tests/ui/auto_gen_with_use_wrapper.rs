::spacetimedsl::spacetimedsl!();

pub mod record {
    #[spacetimedsl::dsl(plural_accessor = records, method(update = false))]
    #[spacetimedb::table(accessor = record, public)]
    pub struct Record {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        #[use_wrapper(RecordId)]
        #[auto_gen(v4)]
        token: spacetimedb::Uuid,
    }
}

fn main() {}
