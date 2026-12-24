use {
    super::reference::ReferencingTable,
    crate::api::dsl::{
        column::SpacetimeDSLColumnMethods,
        hook::SpacetimeDSLMethodHooks,
        method::{SpacetimeDSLArg, SpacetimeDSLMethod},
        soft_delete::SoftDeleteMarker,
        wrapper::WrapperMethod,
    },
    proc_macro2::TokenStream,
    syn::Ident,
};

/// How many rows a singleton table holds, which decides which methods it earns.
///
/// `WithoutDefault` is `#[dsl(singleton)]`: at most one row, and `get_<table>` fails while
/// the row is absent. `WithDefault` is `#[dsl(singleton(with_default))]`: exactly one row
/// from the caller's point of view, because `get_<table>` falls back to the default the
/// table's struct supplies through the `DefaultSingleton` trait.
#[derive(Clone, Copy, PartialEq)]
pub enum SingletonKind {
    WithoutDefault,
    WithDefault,
}

/// Whether `#[spacetimedsl::dsl]` declares an ordinary table or a singleton.
#[derive(Clone)]
pub enum SpacetimeDSLTableKind {
    /// A table without `singleton`, which holds any number of rows.
    Normal {
        /// `plural_accessor = ...`, used in the names of the methods which return many rows,
        /// such as `get_all_entities`.
        plural_accessor: Ident,
    },
    /// `#[dsl(singleton)]` or `#[dsl(singleton(with_default))]`. A singleton has no
    /// `plural_accessor`: it holds one row, so no method returns many.
    Singleton(SingletonKind),
}

/// What `#[spacetimedsl::dsl]` declares for the struct.
#[derive(Clone)]
pub struct SpacetimeDSLTable {
    /// Whether the table is an ordinary table, with its `plural_accessor`, or a singleton.
    pub kind: SpacetimeDSLTableKind,
    /// `method(update = ...)`, which every `#[dsl]` states.
    pub has_update_method: bool,
    /// `method(delete = ...)`, `true` unless stated otherwise.
    pub has_delete_method: bool,
    /// The column a soft deletion writes, if the table is soft-deletable.
    ///
    /// `Some` and `#[dsl(method(soft_delete = true))]` imply each other: the parser rejects
    /// either one without the other, so this is the single question every generator asks.
    pub soft_delete_marker: Option<SoftDeleteMarker>,
    /// The column the create method sets to the current timestamp: `#[set_on_create]`, or
    /// one of the conventional names `created_at` and `inserted_at`. `None` when there is none.
    pub on_insert_set_current_timestamp_column_name: Option<Ident>,
    /// The column the update method sets to the current timestamp: `#[set_on_update]`, or
    /// one of the conventional names `modified_at` and `updated_at`. `None` when there is none.
    pub on_update_set_current_timestamp_column_name: Option<Ident>,
    /// The tables `#[referenced_by(...)]` on the primary key column names.
    pub referencing_tables: Vec<ReferencingTable>,
    /// The items which pair the table with the tables on the other side of its foreign keys:
    /// the facts it states about itself for their checks, the checks it makes of them, each a
    /// trait whose `#[diagnostic::on_unimplemented]` says what to change, and the checks
    /// through which its cascades reach the tables referencing it. Emit them once per table,
    /// at module level.
    pub pairing: TokenStream,
    /// A deprecation warning at each `#[spacetimedsl::dsl]` argument written in a deprecated
    /// form, which names its replacement. Empty when there is none. Emit them once per table,
    /// at module level.
    pub deprecation_warnings: TokenStream,
    /// The `Create<Table>` struct the create method takes, or `Send<Table>` on an outbox. `None`
    /// when the table has no create method, or when that method asks for no column and no before
    /// hook takes the struct.
    pub create_dsl_method_arg: Option<CreateDSLMethodArg>,
    /// The hooks `#[dsl(hook(...))]` declares.
    pub hooks: SpacetimeDSLMethodHooks,
    /// The documentation `#[spacetimedsl::dsl]` appends to the struct's own: the table's
    /// foreign keys and the tables which reference it. Empty when it has neither.
    pub struct_doc_comment: String,
}

/// Public because `spacetimedsl_derive` emits the table type of every table it accepts, and the
/// tables on the other side of its foreign keys name it.
pub use crate::internal::dsl::method::naming::table_type_name;

/// The `Create<Table>` struct the create method takes, with one field per column the caller
/// supplies.
#[derive(Clone)]
pub struct CreateDSLMethodArg {
    /// `Create<Table>`, such as `CreateEntity`.
    pub struct_name: Ident,
    /// The fields of the struct.
    pub struct_members: Vec<SpacetimeDSLArg>,
    /// The definition of the struct.
    pub struct_impl: TokenStream,
}

/// The two entry points one kind of removal earns.
///
/// Both exist or neither does: a removal reaches a table either one row at a time or many
/// at once, and a foreign key on the other side does not know which method will reach it.
#[derive(Clone)]
pub struct CascadeEntryPoints {
    /// Called after one row was removed.
    pub after_one_row: SpacetimeDSLMethod,
    /// Called after many rows were removed at once.
    pub after_multiple_rows: SpacetimeDSLMethod,
}

/// The cascade entry points a table earns when another table references it.
///
/// One pair per kind of removal the table can perform: `on_deletion` when it has a delete
/// method, `on_soft_deletion` when it is soft-deletable, both when it is both. At least one of
/// the two is `Some`.
#[derive(Clone)]
pub struct OnDeleteStrategiesOfReferencingTables {
    /// `Some` when the table has a delete method.
    pub on_deletion: Option<CascadeEntryPoints>,
    /// `Some` when the table is soft-deletable.
    pub on_soft_deletion: Option<CascadeEntryPoints>,
}

/// The strategy implementations a table earns for one table it references.
///
/// One of these per referenced table, which is why `SpacetimeDSLTableMethods` holds a
/// `Vec` of them rather than parallel `Vec`s that could go out of step. Inside, one pair
/// per kind of removal this table's foreign keys to that table declare a strategy for.
///
/// They are the methods of `internal::References<referenced_table_type,
/// referenced_primary_key_type>`, which the table type of this table implements for every
/// table it references: emit one impl per referenced table, even when both pairs are `None`,
/// because the referenced table calls into it and the trait's default bodies stand in for the
/// removals without a strategy.
#[derive(Clone)]
pub struct OnDeleteStrategiesOfTheReferencedTable {
    /// The table type of the referenced table, such as `crate::warehouse::WarehouseTable`.
    pub referenced_table_type: syn::Path,
    /// The type of the referenced table's primary key, as the foreign key columns spell it.
    pub referenced_primary_key_type: syn::Path,
    /// `Some` when the foreign keys declare an `on_delete` strategy.
    pub on_deletion: Option<CascadeEntryPoints>,
    /// `Some` when the foreign keys declare an `on_soft_delete` strategy.
    pub on_soft_deletion: Option<CascadeEntryPoints>,
}

/// The DSL methods of a table which belong to no single column.
#[derive(Clone)]
pub struct SpacetimeDSLTableMethods {
    /// `create_<table>`, or `send_<table>` on an outbox. `None` on a `SingletonKind::WithDefault`
    /// table: its row is written by `upsert_<table>`, so it has no create method and no
    /// `Create<Table>` argument struct.
    ///
    /// This field and `SpacetimeDSLTable::create_dsl_method_arg` hold the method that adds a row,
    /// whatever the table calls it, since `insert` would name only one of `Operation::Insert` and
    /// `Operation::Send`.
    pub create: Option<SpacetimeDSLMethod>,
    /// `get_all_<plural_accessor>`. `None` on a singleton.
    pub get_all: Option<SpacetimeDSLMethod>,
    /// `count_of_all_<plural_accessor>`. `None` on a singleton.
    pub get_count: Option<SpacetimeDSLMethod>,
    /// The cascade entry points the tables named in `#[referenced_by(...)]` call when a row
    /// of this table is removed. `None` when no table references this one, or when this table
    /// neither deletes nor soft-deletes rows.
    pub on_delete_strategies_of_referencing_tables: Option<OnDeleteStrategiesOfReferencingTables>,
    /// The strategy implementations for each table this table references.
    pub on_delete_strategies_of_this_table: Vec<OnDeleteStrategiesOfTheReferencedTable>,
    /// `get_by_primary_key`, the lookup the table type of this table offers the tables whose
    /// foreign keys reference it. Emit it as an associated function of the table type. `None`
    /// for a singleton, which no foreign key can reference.
    pub get_by_primary_key: Option<SpacetimeDSLMethod>,
    /// The methods of each multi-column index, in the order of
    /// `SpacetimeDBTable::multi_column_indices`.
    pub multi_column_indices: Vec<SpacetimeDSLColumnMethods>,
    /// Methods this table adds to the wrapper types of its foreign key columns.
    pub wrapper_methods: Vec<WrapperMethod>,
    /// Methods this table adds to the wrapper type of its primary key, one per foreign key
    /// column besides the primary key, which look up the row that column of the row with a key
    /// references, such as `server_id.get_season(&dsl)`.
    ///
    /// Every table of a struct shares the struct's wrapper types, so the key names a row in
    /// each of them and the lookup would be ambiguous: `spacetimedsl_derive` emits these methods
    /// only for a struct with a single `#[dsl]` attribute. Empty for a singleton, whose
    /// injected primary key has no wrapper type.
    pub referenced_row_methods: Vec<WrapperMethod>,
}
