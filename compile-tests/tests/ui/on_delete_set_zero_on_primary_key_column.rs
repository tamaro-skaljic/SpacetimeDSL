//! `SetZero` clears the foreign key column and writes the row back through its primary key.
//! When the foreign key column is the primary key, the write goes to the key `0`, where it
//! finds no row or overwrites another one.
//!
//! The error after the first follows from it: the `#[referenced_by]` of the `warehouse` table
//! reports that the `dock` table has to be fixed first.

::spacetimedsl::spacetimedsl!();

pub mod warehouse {
    #[spacetimedsl::dsl(plural_accessor = warehouses, method(update = false, delete = true))]
    #[spacetimedb::table(accessor = warehouse, public)]
    pub struct Warehouse {
        #[primary_key]
        #[auto_inc]
        #[create_wrapper(WarehouseId)]
        #[referenced_by(path = crate::dock, table = dock)]
        id: u64,
    }
}

pub mod dock {
    #[spacetimedsl::dsl(plural_accessor = docks, method(update = true, delete = true))]
    #[spacetimedb::table(accessor = dock, public)]
    pub struct Dock {
        #[primary_key]
        #[use_wrapper(crate::warehouse::WarehouseId)]
        #[foreign_key(path = crate::warehouse, table = warehouse, column = id, on_delete = SetZero)]
        pub warehouse_id: u64,
    }
}

fn main() {}
