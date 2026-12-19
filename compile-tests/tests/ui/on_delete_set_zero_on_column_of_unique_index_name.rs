//! As `on_delete_set_zero_on_unique_multi_column_index_column.rs`, with the unique index
//! given in the deprecated form `unique_index(name = ...)`, which the refusal names the way
//! the declaration writes it.
//!
//! The error after the first follows from it: the `#[referenced_by]` of the `warehouse` table
//! reports that the `shipment` table has to be fixed first.

::spacetimedsl::spacetimedsl!();

pub mod warehouse {
    #[spacetimedsl::dsl(plural_accessor = warehouses, method(update = false, delete = true))]
    #[spacetimedb::table(accessor = warehouse, public)]
    pub struct Warehouse {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper(WarehouseId)]
        #[referenced_by(path = crate::shipment, table = shipment)]
        id: u64,
    }
}

pub mod shipment {
    #[spacetimedsl::dsl(
        plural_accessor = shipments,
        method(update = true, delete = true),
        unique_index(name = warehouse_and_slot),
    )]
    #[spacetimedb::table(
        accessor = shipment,
        public,
        index(accessor = warehouse_and_slot, btree(columns = [warehouse_id, slot])),
    )]
    pub struct Shipment {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper]
        id: u64,

        #[index(btree)]
        #[use_wrapper(crate::warehouse::WarehouseId)]
        #[foreign_key(path = crate::warehouse, table = warehouse, column = id, on_delete = SetZero)]
        pub warehouse_id: u64,

        pub slot: u64,
    }
}

fn main() {}
