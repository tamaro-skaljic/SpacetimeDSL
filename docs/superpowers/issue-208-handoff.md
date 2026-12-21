# Issue 208: Where the Work Stands

Where [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208) stands, for the session that picks it up. That issue upgrades **SpacetimeDSL** to **SpacetimeDB** 2.19.0, with its sub-issues. Like the specs and plans beside it, this file and [`reports/`](reports/) go once the branch is merged.

## Next

- **The spec on typed environment variables:** [#212](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/212). Its brainstorm starts once the maintainer has read the [module unit testing report](reports/2026-12-19-module-unit-testing.md). It starts from [its section below](#typed-environment-variables).
- **The branch:** `upgrade-spacetimedb-to-2.19.0`, from `main`'s `8edf7a4`. Every spec lands on it. One release, 0.30.0, and one pull request into `main`, whose title names every spec, follow the last spec.

## The Specs Done

Each spec has its design in [`specs/`](specs/), its record in [`plans/`](plans/) and its report in [`reports/`](reports/). The reports are the files that the maintainer read. Where they name `.tmp`, they mean scratch files that no longer exist.

1. [Upgrade to SpacetimeDB 2.19.0, with the paired unique index and tiered storage](specs/2026-12-18-upgrade-to-spacetimedb-2-19-design.md): `c947565` to `1f7c9a7`.
2. [Accessor instead of name](specs/2026-12-19-accessor-instead-of-name-design.md): `2f7ed7d` to `235e126`.
3. [Unique indices and naming patterns](specs/2026-12-19-unique-index-and-naming-findings-design.md): `3a620e9` to `6c2ef0e`.
4. [Getters and setters](specs/2026-12-19-getters-and-setters-design.md): `d49ffd0` to `92a0485`, and `38e488c`.
5. [Module unit testing](specs/2026-12-19-module-unit-testing-design.md), [#209](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/209): `806cdcb` to `1dfc890`, and `150595b`.

## The Remaining Specs

They come in this order:

1. [Typed environment variables](#typed-environment-variables), [#212](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/212).
2. [Outboxes](#outboxes), [#210](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/210).
3. [File storage](#file-storage), [#211](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/211). The first spec covered its tiered storage.
4. [Migrations](#migrations), [#213](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/213).

Each one gets the floor:

- SpacetimeDSL accepts what SpacetimeDB accepts.
- The generated code compiles and works.
- What can't work is refused, with a diagnostic that names the fix.

Outboxes also get what's above the floor. Each spec documents its feature in the SpacetimeDB reference of [`docs/DOCUMENTATION.md`](../DOCUMENTATION.md).

No release comes before the last spec, so nothing refuses an outbox table or a `FileRef` key column in the meantime. Until their specs, both pass the parser and fail inside the expansion.

The first spec decided that `spacetimedsl_derive-input` leaves out the table arguments that SpacetimeDSL doesn't read, such as `cache_policy` and canonical names, until a crate needs one.

### Typed Environment Variables

- **The floor:** hooks reach `ctx.env`.
- **Also decided:** the conversions to view contexts carry the caller's `env`, as they've carried its database since the module unit testing spec.
  - A runtime group reads `ctx.env` in a view called from a reducer, once [`examples/test`](../../examples/test) declares its first environment variable.
  - Natively, a reducer's view contexts get SpacetimeDB's default `env` today, so their reads fail.
- **Found in 2.19.0:**
  - `#[spacetimedb::env] struct Env` generates accessors on `ctx.env`.
  - `ctx.env` is a public field of each context that SpacetimeDSL supports, and `TxContext` reaches it through `Deref`.
  - Code that is generic over `T: Context`, such as a hook, can't reach it. A trait like `GetAuth` would.
  - Native tests set it through `TestContext::set_env` and `unset_env`.

### Outboxes

- **The floor:** insert and read methods. Update, delete and soft delete are refused, and so are cascades into an outbox.
- **Above the floor:** a `send_*`-like name for the insert, and foreign keys from an outbox.
- **Found in 2.19.0:**
  - `outbox(receiver::reducer)` turns each row into a call of another module's reducer.
  - `ctx.db.<outbox>()` gives an insert-only handle: `count`, `iter`, `insert`, `try_insert` and read-only index lookups.
  - SpacetimeDSL's update, delete and soft-delete methods fail inside the expansion. `delete` defaults to `true`, so a plain `#[dsl]` outbox fails by default.
  - SpacetimeDB requires a `#[primary_key] #[auto_inc]` column of type `u64` and a `#[target]` column. It refuses an outbox that is also scheduled.
  - The tables of `spacetimedb::outbox!(...)` have no struct that `#[dsl]` could stand on.

### File Storage

- **The floor:** `#[dsl]` tables take `FileId` and `FileRef` columns, `FileRef` key columns work, hooks reach `ctx.files()`, and no message prints a read secret.
- **Above the floor, for later:** [#214](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/214), which keeps rows and their files in step.
- **Found in 2.19.0:**
  - On `ReducerContext`, `ctx.files()` creates, copies, deletes and resolves files. On the view contexts, it only resolves them.
  - A `FileId` grants nothing, while a `FileRef` is a read capability. Both are indexable.
  - The lifecycle reducers `allow_file_upload` and `allow_file_delete` decide uploads and deletions over HTTP.
  - SpacetimeDSL requires `#[create_wrapper]` on key and index columns. It implements `Default`, which `FileRef` lacks, as `Uuid` does. A `#[unique]` column of type `FileRef` fails inside the expansion.
  - SpacetimeDSL's error messages print lookup values through `Display`, and the `Display` of a `FileRef` prints its read secret.
  - In `TestContext`, the file syscalls are stubs that fail, so only a server tests files.

### Migrations

- **The floor:** a migration writes `#[dsl]` rows, with their ids and timestamps, and `dsl(ctx)` works on `MigrationContext`.
- **Above the floor, for later:** [#215](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/215), hooks and integrity checks while a migration writes rows.
- **Found in 2.19.0:**
  - `#[spacetimedb::migration(function = ..., hash = ...)] mod dropped { ... }` declares the old tables.
  - The function gets a `&MigrationContext<Dropped>`. Its `db` holds the new tables, and its `dropped` the old ones.
  - The migration runs once, in the transaction of the publish. An `Err` or a panic aborts the publish.
  - `spacetime migrate generate` writes `mod dropped` from the database's schema, as plain `#[spacetimedb::table]` structs with `pub` fields. So `#[dsl]` never meets a dropped table.
  - A migration can't write `#[dsl]` rows today, for two reasons:
    - Their ids and timestamps are private columns, so a migration in another module can't build the struct.
    - `create_*` gives the ids and timestamps new values rather than keeping the old ones.
  - `dsl(ctx)` needs `T: WriteContext`, which requires `spacetimedb::CtxDbWrite`. `MigrationContext` doesn't implement it, and the orphan rule keeps SpacetimeDSL from adding it.
  - There are two ways out: a pull request to SpacetimeDB, or a trait of SpacetimeDSL's own in place of `CtxDbWrite`.
  - `TestContext` runs no migration.

## SpacetimeDB's Side

- **[#6908](https://github.com/clockworklabs/SpacetimeDB/issues/6908):** natively, `ReducerContext::as_read_only()`, `as_anonymous_read_only()` and `ViewContext::as_anonymous()` build view contexts on the host's database, with the default `env`.
  - SpacetimeDSL works around both through `read_only_database_and_environment_of`, in [`src/as_view_context.rs`](../../src/as_view_context.rs).
  - The fix is [#6911](https://github.com/clockworklabs/SpacetimeDB/pull/6911). Its end-to-end test is this repository's branch `e2e-spacetimedb-view-contexts-of-a-reducer`.
    - That branch takes `spacetimedb` from the fork's branch `view-contexts-of-a-reducer-on-2.19.0`, drops the workaround, and runs `./x.sh native-test`.
    - It isn't meant to be merged. It stays while #6911 is open.
  - Once a SpacetimeDB release carries the fix, three things follow: require that release, remove `read_only_database_and_environment_of`, and delete the end-to-end branch.
- **[#6909](https://github.com/clockworklabs/SpacetimeDB/issues/6909):** outside a transaction, `TestContext.db`, `view_context()` and `anonymous_view_context()` find tables only by their canonical name.
  - The limit in the guide [Module Unit Testing](../DOCUMENTATION.md#module-unit-testing) links it.
  - The limit goes once #6909 is fixed.
- **[#4439](https://github.com/clockworklabs/SpacetimeDB/issues/4439):** the differences between the context types. [A comment](https://github.com/clockworklabs/SpacetimeDB/issues/4439#issuecomment-7869634802) asks to reopen it, with a table of the context APIs in 2.19.0.
- **For later, in this repository:** [#216](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/216), which puts the runtime's per-context traits on SpacetimeDB's `Ctx*` traits.
