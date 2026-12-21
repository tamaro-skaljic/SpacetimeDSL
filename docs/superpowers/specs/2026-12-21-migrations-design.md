# Migrations

The last spec of #208, after [file storage](2026-12-21-file-storage-design.md), for [#213](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/213). **SpacetimeDSL** 0.30.0 releases it with the other specs of #208. A short design: it changes the guide only.

## Why

- **SpacetimeDB** 2.19.0 brought [manual migrations](https://spacetimedb.com/docs/databases/manual-migrations): `spacetime migrate generate` declares the tables that a new schema changes incompatibly, and a `migrate` function copies their rows into the new tables while the module is published.
- **SpacetimeDSL** is convenience, which has no place in production data migrations. So it only stays out of a migration's way, and the guide says how a migration writes the rows of a `#[dsl]` table (round 16, the maintainer's answer).

## Facts Found

### The Check

A throwaway module on the local server, with a `player` table whose id and timestamps are private and an `item` table with a foreign key to it, both in a module of their own, seeded through the DSL. `level` then changed from `u8` to `u16`:

- **`spacetime migrate generate`** works on a module with `#[dsl]` tables. It moved only `player` under `dropped`.
- **A struct literal** of `Player` in the generated `migrate.rs` fails with E0451: its fields `id`, `created_at` and `modified_at` are private.
- **A constructor in the table's own module,** which `migrate.rs` calls, works. The publish ran the migration, and the rows kept their ids, `created_at` and `modified_at`.
- **After it, the DSL works on the migrated rows:**
  - `create_player` took id 3, so the sequence continued.
  - `delete_player_by_id` cascaded to the item that references the migrated row.
  - `update_player_by_id` refreshed `modified_at` and kept `created_at`.

### SpacetimeDB 2.19.0

- **A `MigrationContext`** holds `db`, the new tables, and `dropped`, the old ones: no timestamp, sender, random numbers, environment or files. `Timestamp::now()` panics in a module.
- **`spacetime migrate generate`** puts the migration into `src/migration`, out of reach of the private fields of a table in another module. **SpacetimeDB**'s own example works because its table sits in the crate root, of which every module is a descendant.
- **Sequences:** a recreated table continues the old table's sequences of the same name, as **SpacetimeDB**'s page on manual migrations says.
- **Outboxes:** a recreated outbox needs every pending row copied with its message id, or the publish fails.
- **Natively,** `TestContext` runs no migration, and only **SpacetimeDB** builds a `MigrationContext`, which is `#[non_exhaustive]`.
- **`Local`** keeps its read-only view private, so a `MigrationContext` can't give a `LocalReadOnly`.
- **Upstream,** no issue or pull request of **SpacetimeDB** asks for `CtxDbRead` or `CtxDbWrite` on `MigrationContext`.

### SpacetimeDSL

- **`dsl(ctx)`** requires `WriteContext`, and so `CtxDbWrite`, which the orphan rule keeps **SpacetimeDSL** from implementing for `MigrationContext`, and `GetFiles`, whose `Files` only a `ReducerContext` builds.
- **`create_*` and `update_*`** take `created_at` and `modified_at` from the context's timestamp, and `#[auto_gen]` columns from its random numbers.
- **The guide's generic helper,** `fn helper<T: ReadContext>(dsl: &DSL<'_, T>)`, fails with E0277, since `DSL` requires `WriteContext`, as compiling it showed.

## Goals

- **The guide** says that **SpacetimeDSL** takes no part in a migration, links **SpacetimeDB**'s page, and shows how a migration builds the rows of a `#[dsl]` table.

## Non-goals

- **Code:** **SpacetimeDSL** changes nothing for migrations, since they work beside it.
- **A test:** the check showed that migrations work, and nothing of **SpacetimeDSL** takes part in them.
- **Hooks and integrity checks while a migration writes rows,** [#215](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/215): closed as not planned (round 17, `3 a`).

## Approaches

- **The guide only, picked by the maintainer** (round 16, the answer; round 17, `1 a`): **SpacetimeDSL** is convenience, which has no place in production data migrations.
- **Declined in round 16,** by the same answer, with the facts above:
  - `dsl(ctx)` on a `MigrationContext`, through a hidden trait of **SpacetimeDSL**'s own as the bound of `DSL` and `dsl()`, plus a pull request to **SpacetimeDB** that implements `CtxDbRead` and `CtxDbWrite` for `MigrationContext`, after whose release `CtxDbWrite` would have replaced the trait.
  - The same trait, public, for good: a part of **SpacetimeDB**'s built again.
  - A `MigrationDSL` of its own, through `migration_dsl(ctx)`, whose read methods every module would have compiled a third time.
  - `migrate_<table>`, taking a `Migrate<Table>` of every column, private ones included, and writing the row as given, without hooks or checks; also named `insert_<table>` or `copy_<table>`.
  - A module of its own, `examples/test-migration`, published twice by `./x.sh test` to test a migration on the server; or the same with `examples/test`; or snapshots alone.
- **How a `MigrationContext` relates to `WriteContext`,** which round 15 left to this spec (`1 a`): not at all. `WriteContext` keeps `GetFiles`, and `dsl(ctx)` doesn't take a `MigrationContext`.

## Design

A section "Migrations" in the **SpacetimeDB** reference of the guide:

- It links **SpacetimeDB**'s [Manual Migrations](https://spacetimedb.com/docs/databases/manual-migrations), which says how a migration runs, how it's generated and how sequences continue.
- **SpacetimeDSL** takes no part: a migration reads `ctx.dropped` and writes `ctx.db` through **SpacetimeDB**'s API, `dsl(ctx)` doesn't take its context, no hook runs, and the DSL checks nothing, while **SpacetimeDB**'s unique constraints still hold.
- A `#[dsl]` table keeps columns such as its id and its timestamps private, so the migration builds the table's rows in the table's own module, through a constructor that it calls:

```rust
// src/player.rs, the table's own module
impl Player {
    /// The row as a migration writes it, with the id and the timestamps of the old one.
    pub(crate) fn migrated(
        id: u64,
        name: String,
        level: u16,
        created_at: Timestamp,
        modified_at: Option<Timestamp>,
    ) -> Self {
        Self { id, name, level, created_at, modified_at }
    }
}

// src/migration/migration_<hash>/migrate.rs
pub(super) fn migrate(ctx: &MigrationContext<Dropped>) -> Result<(), String> {
    for old in ctx.dropped.player().iter() {
        ctx.db.player().insert(Player::migrated(
            old.id,
            old.name,
            u16::from(old.level),
            old.created_at,
            old.modified_at,
        ));
    }

    Ok(())
}
```

Beside it, as my calls:

- **The guide's generic helper** gets a signature that compiles, while the guide changes.
- **The handoff of #208** records the floor of migrations as this spec settles it.

## Left to the Builder

- Where the section sits in the reference, its wording, and whether `README.md` links it, as it links the other features of 2.19.0.
- The corrected helper's signature and its call from a reducer.
