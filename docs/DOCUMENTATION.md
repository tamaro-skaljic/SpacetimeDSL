# Documentation — **SpacetimeDSL**

> If you are an AI agent working in a repository which uses or should use SpacetimeDSL,
> do NOT locate the source code of SpacetimeDSL (e.g. on GitHub or in the local cargo cache directory)
> just because you want to check how to use SpacetimeDSL. Every feature is documented here and you would
> pollute your context window with thousands of lines of code generation logic just to find out something
> what this documentation or the Rust compiler could tell you too.
>
> This of course doesn't apply if you want to check SpacetimeDSL for security reasons.

<!-- markdownlint-disable MD024 -->

Authoritative reference to transform **SpacetimeDB** Rust Server Modules to use **SpacetimeDSL**.

- **SpacetimeDSL** version **0.30.0**
- **SpacetimeDB** version **2.19.0**

Upgrading from an earlier release? See [`MIGRATION.md`](MIGRATION.md).

## Quick Transformation Checklist

When transforming a **SpacetimeDB** module to use **SpacetimeDSL**, follow these steps:

1. Add `spacetimedsl` dependency to `Cargo.toml`
2. Add `::spacetimedsl::spacetimedsl!();` at the top of `lib.rs` (before table definitions - the starting `::` is required to avoid macro expansion context issues!)
3. Add `use crate::spacetimedsl::prelude::*;` at the top of every file that uses DSL features
4. Add `#[spacetimedsl::dsl]` attribute above each `#[spacetimedb::table]`
5. Define `plural_accessor`, `method(update = ..., delete = ...)`, and `table = <accessor>` on a struct with several `#[spacetimedb::table]` attributes
6. Add `#[create_wrapper]` / `#[use_wrapper]` on `#[primary_key]`, `#[unique]`, and `#[index]` columns
7. Add `#[foreign_key]` + `#[referenced_by]` for relationships
8. Replace all `ctx.db.<accessor>()` calls with DSL methods
9. Change reducer return type to `Result<(), SpacetimeDSLError>`

---

## Project Overview & Architecture

**SpacetimeDSL** is the first and (as of February 2026) only **SpacetimeDB** Rust Server Module meta-framework. It is a procedural macro crate that

- provides an ergonomic DSL for **SpacetimeDB**,
- generates type-safe CRUD operations,
- enforces referential integrity, and
- adds features missing from vanilla **SpacetimeDB**:
  - **Foreign keys** with cascade delete, set-zero, error, and ignore strategies
  - **Unique multi-column indices** with enforcement on create/update
  - **Hooks** (before/after insert, update, delete)
  - **Wrapper types** eliminating primitive obsession
  - **Automatic getters and setters** (getters, mut-getters and setters) with column-level mutability constraints
  - **Smart defaults** for auto-inc, timestamps
  - **Rich error types** with metadata

**Key insight**: **SpacetimeDB** lacks foreign keys, multi-column unique constraints, hooks, physical keys, and column-level mutability constraints. **SpacetimeDSL** enforces them at compile/runtime by generating validation code.

---

## Installation & Setup

### Cargo.toml

```toml

# https://crates.io/crates/spacetimedsl The SpacetimeDB Rust Server Module meta-framework
spacetimedsl = { version = "0.30.0" }

```

### Required Setup

Add this call once at the top of your crate root (`lib.rs`), before any table definitions:

```rust
::spacetimedsl::spacetimedsl!();
```

This generates a `crate::spacetimedsl` module containing the `DSL` and `ReadOnlyDSL` structs, their constructor functions, and the prelude. The code `#[spacetimedsl::dsl]` generates reaches the runtime only through this module, so it works in any module of your crate, the crate root included — there, spell the attribute `#[::spacetimedsl::dsl]`, because `spacetimedsl` alone names both the crate and this module. A hand-written `impl spacetimedsl::Wrapper<…>` outside the crate root keeps naming the runtime crate directly and stays valid.

Then add this import at the top of every file that uses DSL features, alongside your `use spacetimedb::...` imports:

```rust
use crate::spacetimedsl::prelude::*;
```

### Prelude Exports

`crate::spacetimedsl::prelude` provides these types and functions:

- `DSL`, `ReadOnlyDSL` — DSL context structs (generated into your crate)
- `dsl`, `read_only_dsl` — constructor functions
- `DSLMethodHooks`, `DefaultSingleton` — what hooks and `singleton(with_default)` tables implement
- Everything in `spacetimedsl::prelude`, the one list of the runtime's items, which the crate root of `spacetimedsl` re-exports as well:
  - `Context`, `ReadContext`, `WriteContext` — context traits
  - `Wrapper` — trait for wrapper types
  - `DeletionResult`, `DeletionResultEntry`, `OnDeleteStrategy`, `OnDeleteStrategyFailure` — deletion types
  - `SpacetimeDSLError`, `ReferenceIntegrityViolationError` — error types
  - `err!` — `Err(SpacetimeDSLError::Error(…))` with a message built like `format!`
  - `GetAuth`, `GetSender`, `GetTimestamp`, `NewUUID`, `GetConnectionId`, `GetEnvironment`, `GetFiles`, `GetModuleIdentity`, `GetRandom`, `GetRandomNumberGenerator`, `GetImmutableDatabase`, `GetMutableDatabase`, `AsReducerContext`, `AsViewContext`, `AsAnonymousViewContext` — traits for the parts of a context
  - `Itertools` — re-exported from `itertools` crate
- `AnonymousViewContext`, `Identity`, `ProcedureContext`, `ReducerContext`, `ScheduleAt`, `SpacetimeType`, `Table`, `TimeDuration`, `Timestamp`, `ViewContext`, `rand::Rng` — re-exported from `spacetimedb`

### Cross-Module Imports

The prelude imports DSL core types from `crate::spacetimedsl`. DSL methods are generated as direct `pub fn` implementations on `DSL<T>` and `ReadOnlyDSL<T>` — no traits to import. In multi-module projects you only need to import method argument structs, wrapper types, and table structs from the modules that define them:

```rust
use crate::entity::{EntityId, CreateEntityRelationship};
```

The `spacetimedsl::itertools` re-export is also available via the prelude if you need itertools without adding a direct dependency.

---

## **SpacetimeDB** Server-Side Reference

All examples below use **SpacetimeDSL** syntax. This section covers only server-side patterns — **SpacetimeDSL** is not available in clients.

### Table Definitions

Tables use `#[spacetimedb::table(...)]` macro on `pub struct`. Do NOT derive `SpacetimeType` on tables.

**Vanilla SpacetimeDB:**

```rust
use spacetimedb::{table, reducer, Table, ReducerContext, Identity, Timestamp};

#[spacetimedb::table(accessor = user, public)]
pub struct User {
    #[primary_key]
    identity: Identity,

    #[unique]
    username: String,

    online: bool,
}

#[spacetimedb::table(accessor = message, public)]
pub struct Message {
    #[primary_key]
    #[auto_inc]
    id: u64,

    sender: Identity,
    text: String,
    sent: Timestamp,
}

#[spacetimedb::table(accessor = task, public)]
pub struct Task {
    #[primary_key]
    #[auto_inc]
    pub id: u64,

    #[index(btree)]
    pub owner_id: Identity,

    pub title: String,
}
```

> **Note on index syntax:**
> Use `#[index(btree)]` on a single column for single-column indices.
>
> Use table-level `index(accessor = ..., btree(columns = [...]))` only for multi-column indices. On a `#[unique]` or `#[primary_key]` column, a single-column `index(...)` is that column's one unique index: see [By Unique Column](#by-unique-column).

**With SpacetimeDSL:**

```rust
use spacetimedb::{table, reducer, Table, ReducerContext, Identity, Timestamp};
use crate::spacetimedsl::prelude::*;

#[spacetimedsl::dsl(plural_accessor = users, method(update = true, delete = true))]
#[spacetimedb::table(accessor = user, public)]
pub struct User {
    #[primary_key]
    #[create_wrapper]
    identity: Identity,

    #[unique]
    #[create_wrapper]
    username: String,

    pub online: bool,
}

#[spacetimedsl::dsl(plural_accessor = messages, method(update = false))]
#[spacetimedb::table(accessor = message, public)]
pub struct Message {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    sender: Identity,
    text: String,
    sent: Timestamp,
}

#[spacetimedsl::dsl(plural_accessor = tasks, method(update = true, delete = true))]
#[spacetimedb::table(accessor = task, public)]
pub struct Task {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[index(btree)]
    #[use_wrapper(UserId)]
    pub owner_id: Identity,

    pub title: String,
}
```

#### Table Options

```rust
#[spacetimedb::table(accessor = my_table)]           // Private table (default)
#[spacetimedb::table(accessor = my_table, public)]   // Public — clients can subscribe
#[spacetimedb::table(accessor = my_table, name = "my_tables")]  // Canonical name, which the database stores, instead of one derived from the accessor
#[spacetimedb::table(accessor = my_table, cache_policy = required_on_disk)]  // How far the table's rows may be evicted: required_in_memory (default, not at all), required_on_disk (to local disk) or no_requirement (any tier, remote storage included)
#[spacetimedb::table(accessor = my_table, index(accessor = by_owner, name = "my_tables_by_owner", btree(columns = [owner])))]  // An index's canonical name
```

`#[spacetimedsl::dsl]` passes these arguments on unchanged. Its own arguments name a table and an index by their accessors, also where they have canonical names.

#### Column Attributes

**Vanilla SpacetimeDB:**

```rust
#[primary_key]           // Primary key (auto-indexed, enables .find())
#[auto_inc]              // Auto-increment (use with #[primary_key])
#[unique]                // Unique constraint (enables .find())
#[index(btree)]          // B-Tree index (enables .filter())
```

**With SpacetimeDSL (additional attributes):**

```rust
#[create_wrapper]        // Generates a wrapper type (e.g., EntityId) — required on #[primary_key], #[unique], #[index] columns
#[create_wrapper(Name)]  // Generates a wrapper with a custom name
#[use_wrapper(Name)]     // Reuses an existing wrapper type
#[foreign_key(path = self, table = entity, column = id, on_delete = Delete)]  // Foreign key constraint
#[referenced_by(path = self, table = position)]                               // Marks PK as referenced by another table's FK
#[auto_gen(v4)]          // Fills a private `Uuid` column with a random UUID v4 on create (needs #[create_wrapper])
#[auto_gen(v7)]          // Fills a private `Uuid` column with a sortable UUID v7 on create (needs #[create_wrapper])
#[creation_default(0)]   // Fills the column on create instead of asking for it in Create{Table}
#[disallow(zero)]        // Refuses to write 0, or Uuid::NIL, into the column
```

### ReducerContext API

**Vanilla SpacetimeDB:**

```rust
ctx.sender()     // Method call — returns Identity of the caller
ctx.timestamp    // Field access — current Timestamp
ctx.db           // Field access — database handle
ctx.rng()        // Method call — deterministic RNG
```

**With SpacetimeDSL:**

```rust
let dsl = dsl(ctx);
dsl.ctx().sender()     // Identity of the caller
dsl.ctx().timestamp    // Current Timestamp
dsl.ctx().db           // Database handle (avoid using directly — prefer DSL methods)
dsl.ctx().rng()        // Deterministic RNG
dsl.ctx().new_uuid_v4()? // Random UUID v4 (`NewUUID` trait, fails outside reducers)
dsl.ctx().new_uuid_v7()? // Sortable UUID v7 (`NewUUID` trait, fails outside reducers)
```

**Common mistakes**:

- `ctx.sender` (field access) — WRONG, use `dsl.ctx().sender()` (method call)
- `ctx.timestamp()` (method call) without `?` — WRONG, since `GetTimestamp`'s `timestamp()` returns a `Result`: use `dsl.ctx().timestamp` (field access), or `dsl.ctx().timestamp()?` in code that is generic over the context
- `ctx.db()` (method call) — WRONG, use `dsl.ctx().db` (field access)
- `ctx.rng` (field access) — WRONG, use `dsl.ctx().rng()` (method call)

### Reducers

```rust
#[reducer]
pub fn send_message(ctx: &ReducerContext, text: String) -> Result<(), SpacetimeDSLError> {
    let dsl = dsl(ctx);

    if text.is_empty() {
        return err!("Message cannot be empty");
    }

    // Use DSL methods for all database operations
    dsl.create_message(CreateMessage {
        sender: dsl.ctx().sender(),
        text,
    })?;

    Ok(())
}
```

Key rules:

- Context is always `&ReducerContext` (immutable reference)
- Return `Result<(), SpacetimeDSLError>` (auto-converts to `String` for **SpacetimeDB**)
- Never return data from reducers — they are transactional
- Reducers must be deterministic — no filesystem, network, `std::time` or `std::rand`

### Lifecycle Hooks

```rust
// Called when module is first published
#[reducer(init)]
pub fn init(ctx: &ReducerContext) -> Result<(), SpacetimeDSLError> {
    let dsl = dsl(ctx);

    Ok(())
}

// You can disconnect a client immediately by returning an error.
#[reducer(client_connected)]
pub fn client_connected(ctx: &ReducerContext) -> Result<(), SpacetimeDSLError> {
    let dsl = dsl(ctx);
    
    Ok(())
}

#[reducer(client_disconnected)]
pub fn client_disconnected(ctx: &ReducerContext) -> Result<(), SpacetimeDSLError> {
    let dsl = dsl(ctx);

    Ok(())
}
```

### Scheduled Tables

**SpacetimeDSL** does not do anything special with `ScheduleAt` columns — use standard **SpacetimeDB** patterns:

```rust
use spacetimedb::{table, reducer, ReducerContext, ScheduleAt, Timestamp};

#[spacetimedsl::dsl(plural_accessor = cleanup_jobs, method(update = false))]
#[spacetimedb::table(accessor = cleanup_job, scheduled(cleanup_expired))]
pub struct CleanupJob {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    scheduled_id: u64,

    scheduled_at: ScheduleAt,
    target_id: u64,
}

#[reducer]
pub fn cleanup_expired(ctx: &ReducerContext, job: CleanupJob) -> Result<(), SpacetimeDSLError> {
    let dsl = dsl(ctx);
    // Do something...
    // Job row is auto-deleted after reducer completes for ScheduleAt::Time, for ScheduleAt::Interval it is rescheduled for the next interval time.
    log::info!("Cleaning up: {}", job.target_id);
    Ok(())
}

// Schedule a job
#[reducer]
pub fn schedule_cleanup(ctx: &ReducerContext, target_id: u64, delay_ms: u64) -> Result<(), SpacetimeDSLError> {
    let dsl = dsl(ctx);

    let future_time = dsl.ctx().timestamp()? + std::time::Duration::from_millis(delay_ms);
    dsl.create_cleanup_job(CreateCleanupJob {
        scheduled_at: ScheduleAt::Time(future_time),
        target_id,
    })?;

    Ok(())
}

// Cancel by deleting the row
#[reducer]
pub fn cancel_cleanup(ctx: &ReducerContext, job_id: u64) -> Result<(), SpacetimeDSLError> {
    let dsl = dsl(ctx);

    dsl.delete_cleanup_job_by_scheduled_id(CleanupJobScheduledId::new(job_id))?;

    Ok(())
}
```

### Procedures

Procedures allow side effects (HTTP, filesystem) that reducers cannot do. Use the `try_with_tx` + DSL pattern for database access inside procedures:

```rust
#[spacetimedb::procedure]
pub fn my_procedure(ctx: &mut ProcedureContext) -> Result<(), SpacetimeDSLError> {
    ctx.try_with_tx(|ctx| {
        let dsl = dsl(ctx);
        // Use DSL methods here
        Ok(())
    })
}
```

### Views

Views use `read_only_dsl(ctx)` — this is for views only, never for reducers:

```rust
#[spacetimedb::view(accessor = my_view, public)]
pub fn my_view(ctx: &ViewContext) -> Option<Entity> {
    let dsl = read_only_dsl(ctx);

    dsl.get_config()?.ok()
}
```

### Custom Types

Use `#[derive(SpacetimeType)]` for non-table structs/enums used as fields or reducer parameters.

Never derive `SpacetimeType` on `#[spacetimedb::table]` structs.

```rust
use spacetimedb::SpacetimeType;

#[derive(SpacetimeType, Clone, Debug, PartialEq)]
pub struct Point2D {
    pub x: f32,
    pub y: f32,
}

#[derive(SpacetimeType, Clone, Debug, PartialEq)]
pub enum LoginStatus {
    LoggedIn,
    LoggedOut,
}
```

### Logging

```rust
use spacetimedb::log;

log::trace!("Detailed trace");
log::debug!("Debug info");
log::info!("Information");
log::warn!("Warning");
log::error!("Error occurred");
```

### Typed Environment Variables

**SpacetimeDB**'s [`#[spacetimedb::env]`](https://docs.rs/spacetimedb/2.19.0/spacetimedb/attr.env.html) declares the environment variables of a module, whose values each publish supplies, and generates a trait named after its struct, such as `EnvAccess` for `Env`, with an accessor per variable. A reducer reads them through `ctx.env`, and a hook, which is generic over its context, through `dsl.ctx().env()`, which `GetEnvironment` gives every context:

```rust
#[derive(spacetimedb::EnvironmentValue)]
pub enum SignUps {
    Open,
    Closed,
}

#[spacetimedb::env]
pub struct Env {
    pub SIGN_UPS: SignUps,
}

#[spacetimedsl::hook]
fn before_account_insert(
    dsl: &DSL<'_, T>,
    create_request: CreateAccount,
) -> Result<CreateAccount, SpacetimeDSLError> {
    match dsl.ctx().env().SIGN_UPS() {
        SignUps::Open => Ok(create_request),
        SignUps::Closed => err!("Sign-ups are closed"),
    }
}
```

Where `Env` lives in another module, the hook's module imports its trait, such as `use crate::config::EnvAccess;`. The view contexts that `as_view_context()` and `as_anonymous_view_context()` give read the environment of the context that they convert, so a view that a reducer calls reads the reducer's.

### Outboxes

`outbox(receiver::reducer)` on `#[spacetimedb::table]` makes a table an outbox: once a transaction commits, **SpacetimeDB** sends each of its rows as a call of a reducer of another module, and deletes the row once it has the result. The table compiles against the receiving module's bindings, which `spacetime generate --lang rust --bindings module --module-path <receiver> --out-dir <dir>` writes into a module of the sending crate.

**SpacetimeDB** sends the rows for each receiving database in order, and retries each call until it has a result: while the receiver isn't published, the call gets HTTP 404 and is retried with a backoff, and its row stays, so the sending module can be published before its receiver.

In **SpacetimeDB** 2.19.0, a module can't send to itself through an outbox.

An outbox's rows are only inserted, so its `#[spacetimedsl::dsl]` writes out `method(update = false, delete = false)`, and its insert, the insert's argument and its hooks say send:

```rust
#[spacetimedsl::dsl(
    plural_accessor = shipment_requests,
    method(update = false, delete = false),
    hook(before(send))
)]
#[spacetimedb::table(accessor = shipment_request, outbox(warehouse::request_shipment))]
pub struct ShipmentRequest {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[target]
    warehouse: warehouse::Identity,

    order_id: u64,
}

#[spacetimedsl::hook]
fn before_shipment_request_send(
    dsl: &DSL<'_, T>,
    send_request: SendShipmentRequest,
) -> Result<SendShipmentRequest, SpacetimeDSLError> {
    // An outbox takes no foreign key, so the hook checks that the order exists.
    dsl.get_order_by_id(OrderId::new(send_request.order_id))?;

    Ok(send_request)
}

#[spacetimedb::env]
pub struct Env {
    /// The warehouse's database, in hex, which the environment names rather than a caller.
    pub WAREHOUSE_IDENTITY: String,
}

#[spacetimedb::reducer]
pub fn ship_order(ctx: &ReducerContext, order_id: u64) -> Result<(), SpacetimeDSLError> {
    let warehouse = match Identity::from_hex(&ctx.env().WAREHOUSE_IDENTITY()) {
        Ok(warehouse) => warehouse,
        Err(error) => return err!("WAREHOUSE_IDENTITY holds no identity: {error}"),
    };

    dsl(ctx).send_shipment_request(SendShipmentRequest {
        warehouse: warehouse::Identity(warehouse),
        order_id,
    })?;

    Ok(())
}
```

- `send_<accessor>` takes `Send<Table>` where another table's `create_<accessor>` takes `Create<Table>`, and its errors carry `Action::Send`. The checks of a create, such as those of a `#[disallow]` rule or a unique multi-column index, run on it too, and their messages say send.
- An outbox has no `create_<accessor>` beside it, so that one word, send, names the act wherever an outbox's developer meets it.
- `#[target]`, the column of the receiving database, and `#[param(name = ...)]`, which fills a parameter of another name, pass through to **SpacetimeDB**.
- `hook(before(send))` and `hook(after(send))` run around it, as the insert hooks run around `create_<accessor>`.
- The read methods, such as `get_<accessor>_by_<column>` and `count_of_all_<plural>`, find the rows that are still pending.
- A reducer with `#[spacetimedb::reducer(on_result(<accessor>))]` gets each delivered row with the receiver's `Result<(), String>`, and reaches the DSL through `dsl(ctx)`, as any reducer does.
- [`spacetimedb::outbox!(receiver::reducer)`](https://docs.rs/spacetimedb/2.19.0/spacetimedb/macro.outbox.html) declares an outbox without a struct, which `#[spacetimedsl::dsl]` can't stand on: declare the table as above to use the DSL.

An outbox refuses what its rows can't do, each with a diagnostic that names the fix:

- `method(...)` other than `update = false, delete = false`, written out, and `soft_delete`;
- the columns that an update or a soft deletion writes: one that [an update refreshes](#automatic-timestamp-refresh), such as `modified_at`, and a [marker column](#the-marker-column), such as `deleted`;
- `singleton`;
- `hook(before(insert))` and `hook(after(insert))`, whose place `before(send)` and `after(send)` take, and the hooks of an update, a deletion and a soft deletion, while any other table refuses the send hooks;
- `#[foreign_key]` and `#[referenced_by]` on its columns, and a `#[foreign_key]` of another table that references it, since **SpacetimeDB** deletes a delivered row outside **SpacetimeDSL**: a `before(send)` hook checks a row that a message refers to.

### File Storage

**SpacetimeDB** stores files beside a module's tables: a module creates, copies and deletes them through [`ctx.files()`](https://docs.rs/spacetimedb/2.19.0/spacetimedb/files/struct.Files.html), and clients upload and download them over HTTP, as [**SpacetimeDB**'s guide](https://spacetimedb.com/docs/file-storage/) says. A [`FileId`](https://docs.rs/spacetimedb/2.19.0/spacetimedb/files/struct.FileId.html) names a file and grants nothing, while a [`FileRef`](https://docs.rs/spacetimedb/2.19.0/spacetimedb/files/struct.FileRef.html) is the capability to read it, whose `Display` prints its read secret.

`#[spacetimedsl::dsl]` tables take both as columns, also as primary keys, unique and index columns, and foreign keys:

```rust
#[spacetimedsl::dsl(
    plural_accessor = documents,
    method(update = true, delete = true),
    hook(before(insert))
)]
#[spacetimedb::table(accessor = document)]
pub struct Document {
    #[primary_key]
    #[create_wrapper]
    file: FileId,

    #[unique]
    download: FileRef,

    pub title: String,
}

#[spacetimedsl::hook]
fn before_document_insert(
    dsl: &DSL<'_, T>,
    create_document_request: CreateDocument,
) -> Result<CreateDocument, SpacetimeDSLError> {
    let download = dsl.ctx().files().reference(create_document_request.file);

    if download != Some(create_document_request.download) {
        return err!("A document needs a file that exists, with its download!");
    }

    Ok(create_document_request)
}
```

- **Hooks** reach the module's files through `dsl.ctx().files()`, which `GetFiles`, of the [prelude](#prelude-exports), gives the contexts that write, a reducer's and a procedure's transaction. A view resolves files through **SpacetimeDB**'s own `ctx.files()`.
- **Natively,** in [module unit tests](#module-unit-testing), **SpacetimeDB**'s file calls fail: `create`, `copy` and `delete` return an error, while `id`, `reference` and `metadata` panic. Test the file calls of a module on a server.
- **The wrapper of a `FileRef`,** which `#[create_wrapper]` gives a `FileRef` primary key, has no `Default`, since a `FileRef` has none. **SpacetimeDSL** knows a `FileRef` by its spelling, `FileRef`, `spacetimedb::FileRef` or `spacetimedb::files::FileRef`: a `#[create_wrapper]` on an alias or a renamed import of it fails to compile on that `Default`. Spell it one of these ways, or wrap it by hand through `#[use_wrapper]`.
- **A foreign key to a `FileRef` key** checks every value, since no `FileRef` references no row.
- **`#[auto_inc]` and `#[index(direct)]`** on a file column are refused by **SpacetimeDB** itself.
- **Messages** name a `FileRef` through its `Debug`, `FileRef { id: FileId(…), .. }`, which hides its read secret, however its type is spelled, such as through an alias. A [deletion result](#deletionresult) names a row by its raw key, so a hand-written wrapper of a `FileRef` key doesn't print the secret into it either.

A `FileRef` in a public table gives every subscriber the capability to read its file, so keep it in a private table, or in a view that shows it only to those who may read the file.

Prefer `FileId` for keys: a `FileRef` orders by its secret, so a btree range over a `FileRef` column doesn't follow the files' ids, and it carries its read capability wherever the key goes, such as into the foreign keys of other tables.

### Migrations

**SpacetimeDSL** takes no part in a [manual migration](https://spacetimedb.com/docs/databases/manual-migrations), whose page says how **SpacetimeDB** runs it and how `spacetime migrate generate` writes it. The migration reads the old tables through `ctx.dropped` and writes the new ones through `ctx.db`, **SpacetimeDB**'s own API:

- `dsl(ctx)` doesn't take a `MigrationContext`. So no hook runs, and **SpacetimeDSL** checks no foreign key, unique multi-column index or disallowed value, while **SpacetimeDB**'s own unique constraints hold.
- The rows keep the values that the migration gives them, their ids and timestamps included.
- A `MigrationContext` holds only `db` and `dropped`, without a timestamp, a sender, random numbers, the environment or files, and `Timestamp::now()` panics in a module.
- An outbox that the migration recreates needs each pending row copied with its id, or the publish fails.

**SpacetimeDSL** stays out of a migration's way on purpose: it is convenience, which has no place in a production data migration.

**SpacetimeDSL** requires private columns where it fills them, such as the timestamps, and everywhere in a table with [`method(update = false)`](#method-configuration), while a table's id is usually private too, so that it gets no setter. `migrate.rs`, in `src/migration`, can't set them, so the table's own module builds its rows, through a constructor that the migration calls. A table in the crate root needs none, since every module of the crate sees its private fields.

#### Example

A `player` table whose `level` grows from `u8` to `u16`, which no automatic migration does:

```rust
// src/player.rs, the table's own module
#[spacetimedsl::dsl(plural_accessor = players, method(update = true, delete = true))]
#[spacetimedb::table(accessor = player, public)]
pub struct Player {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    pub name: String,

    pub level: u16,

    created_at: Timestamp,

    modified_at: Option<Timestamp>,
}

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
```

```rust
// src/migration/migration_<hash>/migrate.rs, which `spacetime migrate generate` wrote
use super::Dropped;
use crate::player::{Player, player};
use spacetimedb::{MigrationContext, Table};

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

### Module Unit Testing

**SpacetimeDB**'s `TestContext` runs a module's code natively, with `cargo test` and without a server, each test context with a database of its own. It comes with **SpacetimeDB**'s feature `test-utils`, at the version that **SpacetimeDSL** requires, as a dev-dependency, so that the module's `wasm32` build doesn't get it:

```toml
[dev-dependencies]
spacetimedb = { version = "=2.19.0", features = ["test-utils"] }
```

Each of its ways in hands out a context that the DSL wraps as anywhere else:

| Code under test     | `TestContext`'s function                            | The DSL wraps                                                                                |
| ------------------- | --------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| A reducer's logic   | `with_reducer_tx(auth, body)`                       | with `dsl(ctx)`, the `&ReducerContext` of a transaction that commits where `body` gives `Ok` |
| A procedure's logic | `procedure_context(auth)`                           | with `dsl(ctx)`, the `&TxContext` that the procedure's `try_with_tx` opens                   |
| A view              | `view_context(auth)` and `anonymous_view_context()` | with `read_only_dsl(&ctx)`, the view context, which the view function takes as well          |

**SpacetimeDSL** adds no test helpers of its own to `TestContext`.

#### Example

```rust
#[cfg(test)]
mod tests {
    use {
        super::*,
        spacetimedb::test_utils::{TestAuth, TestContext},
    };

    #[test]
    fn a_created_entity_is_found_through_a_view_context() {
        let test_context = TestContext::new().unwrap();

        let entity_id = test_context
            .with_reducer_tx(TestAuth::internal(), |ctx| {
                dsl(ctx).create_entity().map(|entity| entity.get_obj_id())
            })
            .unwrap();

        let view_context = test_context.view_context(TestAuth::internal());

        assert!(read_only_dsl(&view_context).get_entity_by_obj_id(entity_id).is_ok());
    }

    #[test]
    fn my_procedure_succeeds() {
        let test_context = TestContext::new().unwrap();

        my_procedure(&mut test_context.procedure_context(TestAuth::internal())).unwrap();
    }
}
```

#### What differs from a server

- **Sender:** `TestAuth::internal()` calls as the test context's `identity`, `Identity::ZERO` unless the test sets it, without a connection id. `TestAuth::from_jwt_payload(...)` calls as an authenticated client.
- **Clock:** `ctx.timestamp`, and with it the `created_at` and `modified_at` columns, comes from `test_context.clock`, which starts at the Unix epoch, and which `set` and `advance` move.
- **Random numbers:** they start from the seed 0, unless `test_context.rng` sets another.
- **Environment:** its variables hold what `test_context.set_env(..)` sets, since no publish supplies them.
- **Logging:** `log` records show nothing, since **SpacetimeDB** installs its logger only on a server.
- **Procedures:** `procedure_context` needs **SpacetimeDB**'s feature `unstable`, which **SpacetimeDSL**'s dependency on **SpacetimeDB** enables already.

#### Limits

- **Canonical names outside a transaction:** there, `test_context.db`, `view_context(..)` and `anonymous_view_context()` find a table by its canonical name only. Counting the rows of a table whose canonical name differs from its accessor, such as `score2`, canonically `score_2`, or a table with a `name = "..."` of its own, panics with `No such table`, also through `count_of_all_*()`. Index lookups work there, and inside `with_reducer_tx` everything does. **SpacetimeDB**'s issue [#6909](https://github.com/clockworklabs/SpacetimeDB/issues/6909) tracks it, and **SpacetimeDSL** has no workaround for it, so the limit ends with the **SpacetimeDB** release that fixes it.

The rest of `TestContext`, such as `fork()` and `template()`, and the signatures of what this guide names, stand in its source, [`test_utils.rs`](https://github.com/clockworklabs/SpacetimeDB/blob/v2.19.0/crates/bindings/src/test_utils.rs), since docs.rs builds **SpacetimeDB** without `test-utils`.

---

## DSL Core Concepts

### Creating the DSL

For reducers (write access):

```rust
let dsl = dsl(ctx);
```

For procedures (write access):

```rust
ctx.try_with_tx(|ctx| {
    let dsl = dsl(ctx);
    // Do something...
    Ok(())
})
```

For views and anonymous views (read-only access):

```rust
let dsl = read_only_dsl(ctx);
```

Do NOT use `read_only_dsl` in reducers — it is for views only.

### Accessing the Underlying Context

```rust
let ctx = dsl.ctx();        // Returns &ReducerContext
let sender = dsl.ctx().sender();
let ts = dsl.ctx().timestamp;
```

### Best Practice: Create DSL Once

Create the DSL once at reducer start and pass `&DSL` to helper functions:

```rust
#[reducer]
pub fn my_reducer(ctx: &ReducerContext) -> Result<(), SpacetimeDSLError> {
    let dsl = dsl(ctx);
    helper(&dsl)?;
    Ok(())
}
```

### Helper Function Signatures

Concrete signature (recommended for most cases):

```rust
fn helper(dsl: &DSL<'_, ReducerContext>) -> Result<(), SpacetimeDSLError> {
    // ...
    Ok(())
}
```

Trait-bound signatures, for a helper that more than one context calls. A helper that writes, such as one that a reducer and a procedure's transaction share, takes the `DSL` of any `WriteContext`:

```rust
fn helper<T: WriteContext>(dsl: &DSL<'_, T>) -> Result<(), SpacetimeDSLError> {
    // ...
    Ok(())
}
```

A helper that only reads, such as one that a reducer and a view share, takes the `ReadOnlyDSL` of any `ReadContext`, which a reducer builds from its `DSL`:

```rust
fn helper<T: ReadContext>(dsl: &ReadOnlyDSL<'_, T>) -> Result<(), SpacetimeDSLError> {
    // ...
    Ok(())
}

// In a reducer:
helper(&ReadOnlyDSL::from(&dsl))?;

// In a view:
helper(&read_only_dsl(ctx))?;
```

### Method Configuration

Every `#[spacetimedsl::dsl]` attribute requires a `method(...)` configuration:

```rust
#[spacetimedsl::dsl(plural_accessor = entities, method(update = true, delete = true))]
```

Rules:

- `update` is **required** — omitting it causes a compilation error
- `delete` defaults to `true` — it is recommended to always specify it explicitly for clarity
- `soft_delete` defaults to `false` and is described under [Soft Deletion](#soft-deletion)
- `method(update = true, delete = true)` — explicit (recommended)
- `method(update = false)` — delete defaults to true

Compile-time validation:

- `update = true` requires at least one `pub` field ("this column and therefore rows of this table should be mutable") OR a `modified_at`/`updated_at` column
- `update = false` requires all fields to be private AND no `modified_at`/`updated_at` column ("all columns and therefore rows of this table should be immutable")
- `delete = false` generates no delete methods at all, the same way `update = false` generates no update methods. It is good for audit tables, though you should export and delete rows in them from time to time, using the raw **SpacetimeDB** API since no delete DSL methods exist
- A table with `delete = false` may still declare `#[referenced_by]`. The foreign keys which reference it then set neither `on_delete` nor `on_soft_delete`, because its rows are never removed through the DSL
- `delete = true` is required on a table whose `#[foreign_key]` uses `on_delete = Delete`, because that strategy deletes rows of that same table
- Hooks require matching method config (`hook(after(update))` needs `method(update = true)`)

---

## Table Definition with DSL

### Full Syntax

```rust
#[spacetimedsl::dsl(
    plural_accessor = entities,
    method(update = true, delete = true),
    unique_index(accessor = some_index),
    hook(before(insert, update, delete), after(insert, update, delete)),
)]
#[spacetimedb::table(
    accessor = entity,
    index(accessor = some_index, btree(columns = [some_column, another_column])),
    public,
)]
pub struct Entity {
    // columns...
}
```

### Pairing with #[spacetimedb::table]

Every `#[spacetimedsl::dsl]` attribute belongs to one `#[spacetimedb::table]` attribute on the same struct. Write it above that table; on a struct with several tables, name the table with [`table = <accessor>`](#table):

```rust
#[spacetimedsl::dsl(plural_accessor = entities, method(update = true, delete = true))]
#[spacetimedb::table(accessor = entity, public)]
pub struct Entity { ... }
```

### When `#[spacetimedsl::dsl]` Rejects a Table

A rejected `#[spacetimedsl::dsl]` reports why, at the attribute or column that has to change. It reports only its first error.

- **The struct stays** when it carries a `#[spacetimedb::table]`: the table and its accessor `ctx.db.<table>()` keep existing, so code that uses them keeps compiling.
- **Nothing generated exists**, so a call of the rejected table's DSL methods, such as `dsl.get_entity_by_id(…)`, fails as well.
- **Each attribute that depends on it reports one error**: every `#[foreign_key]` that references the rejected table and every `#[referenced_by]` that names it says that the rejected table has to be fixed first. Nothing else of the generated code reports an error: the other tables reach the rejected one only through its [table type](#struct-naming-patterns), which the compiler leaves unreported in a module with a rejected table.
- **A rejection that SpacetimeDB shares**, such as a column of an array, tuple or reference type, also shows **SpacetimeDB**'s own errors, on the column or on `#[spacetimedb::table]`.

```txt
error[E0277]: the `server` table can't be referenced, because it has no accepted `#[spacetimedsl::dsl]`
  --> src/channel.rs:14:49
   |
14 |     #[foreign_key(path = crate::server, table = server, column = id, on_delete = Delete)]
   |                                                 ^^^^^^ fix the `#[spacetimedsl::dsl]` of the `server` table first, or add one
```

### Column Type Spellings

A column's type has to be a path, such as `u64`, `String`, `Option<T>`, `spacetimedb::Timestamp` or a type of your own. Arrays, tuples, references, slices, function pointers, trait objects, `impl Trait` and qualified paths such as `<T as Trait>::Type` are rejected with a diagnostic; wrap such a value in a type of your own, such as a struct deriving `SpacetimeType`.

Where **SpacetimeDSL** checks or treats a column's type specially, it accepts every spelling of that type:

| Type                                           | Accepted spellings                                                            |
| ---------------------------------------------- | ----------------------------------------------------------------------------- |
| `String`                                       | `String`, `std::string::String`, `alloc::string::String`                      |
| `Option<T>`                                    | `Option<T>`, `std::option::Option<T>`, `core::option::Option<T>`              |
| `u8`–`u128`, `i8`–`i128`, `f32`, `f64`, `bool` | bare, `core::primitive::u64`, `std::primitive::u64` (likewise for the others) |
| `Timestamp`, `Uuid`                            | bare, `spacetimedb::Timestamp`, `spacetimedb::Uuid`                           |

Each rooted spelling may also start with `::`, such as `::spacetimedb::Timestamp`. A path to a type of your own crate with the same last name, such as `my_crate::String`, is a different type.

### Singleton Tables

**Single-row tables for global config or state!**

Use `#[spacetimedsl::dsl(singleton)]` to create a table that holds at most one row, or
`#[spacetimedsl::dsl(singleton(with_default))]` for a table that always reads as exactly one row - see
[Singletons With a Default](#singletons-with-a-default-exactly-one-row).

The macro automatically injects a `#[primary_key] id: u8` column (always `0`) and generates simplified methods without the `_by_id` suffix.

**Usage:**

```rust
#[spacetimedsl::dsl(
    singleton,
    method(update = true, delete = true),
)]
#[spacetimedb::table(accessor = game_config, public)]
pub struct GameConfig {
    pub max_players: u32,
    pub game_name: String,
}
```

**Generated methods:**

| Method                                                                          | Description                                 |
| ------------------------------------------------------------------------------- | ------------------------------------------- |
| `create_game_config(CreateGameConfig) -> Result<GameConfig, SpacetimeDSLError>` | Inserts the singleton row with `id = 0`     |
| `get_game_config() -> Result<GameConfig, SpacetimeDSLError>`                    | Gets the singleton row                      |
| `update_game_config(GameConfig) -> Result<GameConfig, SpacetimeDSLError>`       | Updates the singleton row (forces `id = 0`) |
| `delete_game_config() -> Result<DeletionResult, SpacetimeDSLError>`             | Deletes the singleton row                   |

**Singleton constraints:**

- No `plural_accessor` attribute in `#[spacetimedsl::dsl]` (no `get_all_*` / `count_of_all_*` methods generated)
- No `#[index]` or `#[unique]` attributes (`#[foreign_key]` allowed without them here!)
- No `index(...)` in `#[spacetimedb::table]`
- No `#[referenced_by]` (are only allowed on `#[primary_key]` and it's generated automatically for you here)
- Only one `#[spacetimedb::table]` attribute allowed (disallows [multiple `#[spacetimedsl::dsl]` + `#[spacetimedb::table]` pairs on the same struct](#multiple-spacetimedsldsl--spacetimedbtable-on-same-struct))

**Example:**

```rust
// In a reducer:
let mut cfg = dsl.create_game_config(CreateGameConfig {
    max_players: 64,
    game_name: "My Game".to_string(),
})?;

cfg = dsl.get_game_config()?;

cfg.set_max_players(128);

dsl.update_game_config(cfg)?;

dsl.delete_game_config()?;
```

#### Singletons With a Default: Exactly One Row

`#[spacetimedsl::dsl(singleton)]` holds **at most** one row, so `get_*` fails while the row
is absent. Write `#[spacetimedsl::dsl(singleton(with_default))]` instead to hold **exactly** one row from the
caller's point of view: `get_*` then answers with a default the table supplies itself.

The default is **not** written to the table. A read path therefore needs no `WriteContext`,
which is the point of the feature.

**The trait:**

Implement `DefaultSingleton` on the table struct. It is part of the prelude.

> **IMPORTANT:** Do not access `dsl.ctx()` inside the `get_default` method!
>
> SpacetimeDB's (Anonymous) Views allow almost no access to:
>
> - [auth](https://github.com/tamaro-skaljic/SpacetimeDSL/blob/main/src/get_auth.rs),
> - [connection id](https://github.com/tamaro-skaljic/SpacetimeDSL/blob/main/src/get_connection_id.rs),
> - [module identity](https://github.com/tamaro-skaljic/SpacetimeDSL/blob/main/src/get_module_identity.rs),
> - [random](https://github.com/tamaro-skaljic/SpacetimeDSL/blob/main/src/get_random.rs),
> - [random number generator](https://github.com/tamaro-skaljic/SpacetimeDSL/blob/main/src/get_random_number_generator.rs),
> - [sender (user identity)](https://github.com/tamaro-skaljic/SpacetimeDSL/blob/main/src/get_sender.rs), and
> - [timestamp](https://github.com/tamaro-skaljic/SpacetimeDSL/blob/main/src/get_timestamp.rs) (see [SpacetimeDB#4533](https://github.com/clockworklabs/SpacetimeDB/issues/4533)).
>
> This is also the reason why you are only allowed to define `Option<Timestamp>` columns (even for `#[set_on_create]` columns) on `singleton(with_default)`-tables, not `Timestamp` columns.

```rust
use crate::spacetimedsl::prelude::*;
use spacetimedb::Timestamp;

#[spacetimedsl::dsl(singleton(with_default), method(update = true, delete = true))]
#[spacetimedb::table(accessor = world_settings, public)]
pub struct WorldSettings {
    pub maximum_player_count: u32,
    pub world_name: String,
    modified_at: Option<Timestamp>,
}

impl DefaultSingleton for WorldSettings {
    fn get_default(
        dsl: &ReadOnlyDSL<'_, impl ReadContext>,
    ) -> Result<WorldSettings, SpacetimeDSLError> {
        Ok(WorldSettings {
            // The injected primary key is a field like any other, so a struct literal has
            // to name it. `get_*` overwrites it with `0` in any case.
            id: 0,
            maximum_player_count: 8,
            world_name: "Default World".to_string(),
            modified_at: None,
        })
    }
}
```

Through the `dsl: &ReadOnlyDSL` you have read-access to data of other tables but no write-access.
If you want to change data of other tables, you should define [after-insert and/or after-update hooks](#hooks-system)
and call the [`upsert_{table}`](#generated-names-reference) method on `DSL` (the one with write-access).

**Generated methods:**

| Method                                                                             | Description                                                           |
| ---------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| `get_world_settings() -> Result<WorldSettings, SpacetimeDSLError>`                 | Gets the row, or the default while no row exists (doesn't insert it!) |
| `upsert_world_settings(WorldSettings) -> Result<WorldSettings, SpacetimeDSLError>` | Writes the row, whether or not it exists yet (forces `id = 0`)        |
| `delete_world_settings() -> Result<DeletionResult, SpacetimeDSLError>`             | Deletes the row, after which `get_*` gives the default again          |

**Differences to a plain `#[dsl(singleton)]`:**

- There is **no** `create_*` method and **no** `Create*` argument struct. `upsert_*` is the
  only method that writes the row.
- There is **no** `update_*` method. `upsert_*` replaces it.
- `#[dsl(method(update = false))]` is rejected.
- `delete_*` still fails with a `NotFoundError` when no row exists.
  Calling `get_{table}` after that returns the default again.
  If you want you can [disable the delete DSL method](#delete-methods).

**Timestamp columns:**

- A `#[set_on_create]` column is set when `upsert_*` inserts the row. When `upsert_*` updates
  it, the stored value is kept, even if the caller hands in a row built from `get_default`.
- An `#[set_on_update]` column is set to the current time when `upsert_*` updates the row. On
  the insert path it follows `create_*`: `Option<Timestamp>` stays `None`, a plain
  `Timestamp` gets the insert time.

**Hooks:**

The [`before_insert` hook](#hooks-system) of such a table takes the whole row instead of a create request,
because there is no `Create*` struct:

```rust
#[spacetimedsl::hook]
fn before_world_settings_insert(
    dsl: &DSL<'_, T>,
    new_world_settings: WorldSettings,
) -> Result<WorldSettings, SpacetimeDSLError> {
    Ok(new_world_settings)
}
```

`upsert_*` runs the insert hooks on its insert path and the update hooks on its update
path, never both.

**Example:**

```rust
// In a view or a reducer - no row has to exist:
let mut settings = dsl.get_world_settings()?;

settings.set_maximum_player_count(64);

// In a reducer: inserts the row the first time, updates it afterwards.
dsl.upsert_world_settings(settings)?;
```

### `plural_accessor`

The `plural_accessor` parameter is required (except on singleton tables) and names the methods that return or delete many rows, such as `get_all_entities()`, `count_of_all_entities()` and `delete_entities_by_status()`: it is `{plural}` in the [method naming patterns](#method-naming-patterns).

`plural_name = ...` is its deprecated form: it means the same, gets a deprecation warning, and a later release removes it.

### `table`

`#[dsl(table = <accessor>)]` names the `#[spacetimedb::table]` attribute the `#[dsl]` attribute belongs to, by its `accessor`. A `#[dsl]` sees only the `#[table]` attributes below it, because each `#[table]` removes itself from the struct when it expands, so write every `#[dsl]` above its `#[table]`:

- With **several** `#[table]` attributes below the `#[dsl]`, `table` is required.
- With **one** it is optional; when given, it must name that table's accessor.
- A singleton must have exactly one `#[table]` attribute; it may name it with `table` as well.

A `table` which names no `#[table]` attribute below the `#[dsl]` is rejected, and so is a missing `table` where it is required.

### Multiple #[spacetimedsl::dsl] + #[spacetimedb::table] on Same Struct

A single struct can have multiple `#[spacetimedsl::dsl]` + `#[spacetimedb::table]` pairs, each generating a separate table with its own accessor but sharing the same struct definition. Each `#[dsl]` stays above the `#[table]` it names with [`table = <accessor>`](#table):

```rust
#[spacetimedsl::dsl(
    plural_accessor = offline_players,
    table = offline_player,
    method(update = true, delete = true),
)]
#[spacetimedb::table(
    accessor = offline_player,
    public,
)]
#[spacetimedsl::dsl(
    plural_accessor = online_players,
    table = online_player,
    method(update = true, delete = true),
)]
#[spacetimedb::table(
    accessor = online_player,
    index(accessor = name, btree(columns = [name])),
    public,
)]
pub struct Player {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u128,

    pub name: String,
}
```

Here, `Player` is the struct definition for both the `offline_player` and `online_player` tables.

They share the same fields but have different accessors and plural accessors, and only online players can be found by their name.

Wrapper types (see below) are shared across all table instances of the same struct.

---

## Wrapper Types

### Problem

Primitive obsession — passing a raw `u128` where an `EntityId` is expected leads to runtime bugs that the compiler won't catch.

### Solution

**SpacetimeDSL** can generate wrapper types:

```rust
#[primary_key]
#[create_wrapper]            // Generates EntityId wrapper (default: {Table}{Column})
id: u128,

#[primary_key]
#[create_wrapper(EntityId)]  // Custom name
id: u128,

#[use_wrapper(EntityId)]     // Reuses existing wrapper from same module
entity_id: u128,

#[use_wrapper(crate::entity::EntityId)]  // Reuses wrapper from another module
entity_id: u128,
```

### Naming Convention

Default name: `{Table}{Column}`

| Table          | Column      | Wrapper Name          |
| -------------- | ----------- | --------------------- |
| `entity`       | `id`        | `EntityId`            |
| `entity`       | `obj_id`    | `EntityObjId`         |
| `user_profile` | `public_id` | `UserProfilePublicId` |
| `position`     | `id`        | `PositionId`          |

### Wrapper Trait

All wrappers implement:

```rust
pub trait Wrapper<WrappedType: Clone>:
    Clone + PartialEq + PartialOrd + spacetimedb::SpacetimeType + Display
{
    fn new(value: WrappedType) -> Self;
    fn value(&self) -> WrappedType;
}
```

A generated wrapper also implements `Default`, except when it wraps a `spacetimedb::Uuid` or a
[`FileRef`](#file-storage), neither of which has a `Default`. A `Uuid` wrapper has two
constructors instead, which generate a fresh value:

```rust
let id = AccountId::v4(&dsl)?; // Random UUID v4
let id = AccountId::v7(&dsl)?; // UUID v7, sorts in the order the values were generated
```

Use `new` only to wrap a UUID which already exists.

### Requirement

Every `#[primary_key]` column of a table that isn't a singleton needs a wrapper, either `#[create_wrapper]` or `#[use_wrapper]`. A `#[foreign_key]` column needs `#[use_wrapper]`, and an `#[auto_gen]` column `#[create_wrapper]`. A `#[unique]` or `#[index]` column needs none.

### Common Error

```txt
The trait bound `WrapperType: From<NumericType>` is not satisfied.
```

This means you passed a raw number where a wrapper type is expected. Fix by using wrapper types consistently:

```rust
// Wrong:
dsl.get_entity_by_id(dsl.ctx().sender());

// Correct:
dsl.get_entity_by_id(EntityId::new(dsl.ctx().sender()))?; // If you really don't have a wrapper type already at hand
dsl.get_entity_by_id(&entity_id)?;                 // If you have an instance of the wrapper type at hand
dsl.get_entity_by_id(&entity)?;                    // Auto-extracts primary key (recommended every time, except in the below case)
dsl.get_entity_by_id(position.get_entity_id())?;   // Explicit getter (if the primary key isn't wrapped into the entity table's primary key wrapper type but has a column wrapped in it)
```

### `Option<T>` with Wrapper Types

`Option<WrapperType>` columns are supported:

```rust
#[use_wrapper(crate::entity::EntityId)]
pub wrapped_option: Option<u128>,

#[create_wrapper]
pub wrapped_string_option: Option<String>,
```

Getter returns `Option<WrapperType>`:

```rust
let id: Option<EntityId> = entity.get_wrapped_option();
```

Setter accepts `impl Into<Option<WrapperType>>`:

```rust
entity.set_wrapped_option(None);
entity.set_wrapped_option(position.get_entity_id()); // EntityId → Some(EntityId)
entity.set_wrapped_option(&entity);                  // &Entity → Some(EntityId)
```

Mutable getters are NOT generated for wrapped columns (Option or otherwise). Use the setter instead.

Note: `#[unique]` and `#[index]` on `Option` columns is not yet supported by **SpacetimeDB**.

---

## DSL Methods

Through the flat method structure of **SpacetimeDSL** you are able to see which table references which other table. This is impossible in vanilla **SpacetimeDB**.

![All DSL Methods which contain the string `entit`.](entity_dsl_methods.png)

You can see that the `consume_entity_timer`, `food` and `circle` tables each have a at least one column referencing the `entity` table's `id` column.

### Create Structs & Create Methods

#### What Fields are Included

`Create{Table}` structs include ALL non-auto-defaulted fields **regardless of visibility** (pub or private).

#### What Fields are Excluded (Auto-Defaulted)

| Column Pattern                              | Default Value                                |
| ------------------------------------------- | -------------------------------------------- |
| `#[auto_inc]` columns                       | `0` (SpacetimeDB generates the actual value) |
| `created_at: Timestamp`                     | `ctx.timestamp`                              |
| `inserted_at: Timestamp`                    | `ctx.timestamp`                              |
| `modified_at: Option<Timestamp>`            | `None` on create                             |
| `updated_at: Option<Timestamp>`             | `None` on create                             |
| `modified_at: Timestamp`                    | `ctx.timestamp` on create                    |
| `updated_at: Timestamp`                     | `ctx.timestamp` on create                    |
| `#[auto_gen(v4)]` columns                   | A new random UUID v4                         |
| `#[auto_gen(v7)]` columns                   | A new sortable UUID v7                       |
| `#[creation_default(<expression>)]` columns | The expression                               |

Both `created_at`/`inserted_at` and `modified_at`/`updated_at` are recognized aliases. For other
column names, use the bare `#[set_on_create]` or `#[set_on_update]` helper attribute:

```rust
#[set_on_create]
started_at: Timestamp,

#[set_on_update]
finished_at: Option<Timestamp>,
```

`#[set_on_create]` requires `Timestamp`; `#[set_on_update]` requires `Timestamp` or
`Option<Timestamp>`. Both helper columns must have inherited visibility, and `#[set_on_update]`
requires `method(update = true)`. Only one column may claim each role, and a column may not use
both helper attributes. Repeating a helper attribute on its conventional column name is harmless.

A `spacetimedb::Uuid` column marked `#[auto_gen(v4)]` or `#[auto_gen(v7)]` is excluded as well.
The create method fills it through the `v4` or `v7` constructor of its wrapper:

```rust
#[primary_key]
#[create_wrapper]
#[auto_gen(v7)]
id: Uuid,

#[unique]
#[create_wrapper]
#[auto_gen(v4)]
token: Uuid,
```

Use `v7` when the values should sort in creation order, for example on a primary key, and `v4`
when they should reveal nothing about it. An `#[auto_gen]` column must have the type
`spacetimedb::Uuid`, must be private, and must have `#[create_wrapper]`. A table may have more
than one. `#[auto_gen]` works on ordinary and `#[dsl(singleton)]` tables, but not on
`#[dsl(singleton(with_default))]` tables, because they have no create method. Generating a UUID
fails outside reducers, like `ctx.timestamp` does.

#### Defaults of Your Own: `#[creation_default(...)]`

`#[creation_default(<expression>)]` leaves a column out of `Create{Table}` and fills it with the expression instead, each time `create_<table>` builds a row:

```rust
#[spacetimedsl::dsl(plural_accessor = players, method(update = true))]
#[spacetimedb::table(accessor = player, public)]
pub struct Player {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    pub name: String,

    #[creation_default(100)]
    pub coins: u32,

    #[creation_default(Membership::Trial)]
    membership: Membership,
}

// CreatePlayer has: name
let player = dsl.create_player(CreatePlayer { name: "Ada".to_string() })?;
```

- The expression has the column's own type, also on a column with a wrapper type: `#[creation_default(0)]` on `#[use_wrapper(TeamId)] team_id: u64`. On a foreign key column, `0` and `Uuid::NIL` reference no row, so create skips the reference check for them.
- The column may be private or public. A public one keeps its setter, so an update can change it later.
- The `before_insert` hook receives `Create{Table}`, which does not hold the column; the row is built from the expression after the hook.
- The documentation of `create_<table>` lists the defaulted columns under *Defaults*.
- It is rejected on a `singleton(with_default)` table, which has no create method; on the columns create fills in already — `#[auto_inc]`, `#[auto_gen]`, the `set_on_create` and `set_on_update` columns and the soft-delete marker; and on a `#[primary_key]` or `#[unique]` column, where every created row would repeat the value.

#### Usage

Simple example:

```rust
#[spacetimedsl::dsl(plural_accessor = entities, method(update = true, delete = true))]
#[spacetimedb::table(accessor = entity, public)]
pub struct Entity {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u128,

    created_at: Timestamp,

    modified_at: Option<Timestamp>,
}

// CreateEntity has NO fields (all are auto-defaulted)
let entity = dsl.create_entity()?;
```

Example with explicit fields:

```rust
#[spacetimedsl::dsl(singleton, method(update = false))]
#[spacetimedb::table(accessor = config, public)]
pub struct Config {
    // id: u8 is auto-generated as the primary key for singleton tables, so it's not included in CreateConfig
    world_size: i64,
}

// CreateConfig has: world_size
let config = dsl.create_config(CreateConfig {
    world_size: 1000,
})?;
```

Example with wrapper types:

```rust
let player = dsl.create_online_player(CreatePlayer {
    identity: PlayerId::new(dsl.ctx().sender()),
    name: String::new(),
})?;
```

### Get Methods (Read)

#### By Primary Key

Returns `Result<{Table}, SpacetimeDSLError>` (e.g., `Result<Entity, SpacetimeDSLError>`) — errors with `NotFoundError` if not found:

```rust
let entity = dsl.get_entity_by_id(&player)?;           // &Entity → auto-extracts PK
let entity = dsl.get_entity_by_id(player.get_id())?;   // Explicit EntityId
let entity = dsl.get_entity_by_id(EntityId::new(42))?; // Construct wrapper
```

#### By Unique Column

Returns `Result<{Table}, SpacetimeDSLError>` (e.g., `Result<Identifier, SpacetimeDSLError>`):

```rust
let identifier = dsl.get_identifier_by_entity_id(&entity)?;
let identifier = dsl.get_identifier_by_value("PLAYER")?;
```

A `#[unique]` or `#[primary_key]` column paired with an `index(...)` of `#[table]` on it alone, such as `index(accessor = by_email, hash(columns = [email]))` with `#[unique] email`, has one unique index, of the algorithm that the `index(...)` names. Its methods take the column's name, as **SpacetimeDB**'s table handle does: `get_subscriber_by_email`, not `get_subscriber_by_by_email`.

#### By Non-Unique Index

Returns an iterator over matching rows. The method takes the index's accessor: the field's name for `#[index(btree)]` or `#[index(hash)]` on a field, and the `accessor` of a non-unique `index(...)` in `#[table]`, also over one column. So `index(accessor = by_player, btree(columns = [player_id]))` gives `get_circles_by_by_player`, and an accessor without `by_`, such as `player_id`, gives `get_circles_by_player_id`:

```rust
let circles = dsl.get_circles_by_player_id(&player);
for circle in circles {
    // process each circle
}

// Collect into Vec
let circles: Vec<Circle> = dsl.get_circles_by_player_id(&player).collect_vec();
```

#### Get All

Returns an iterator over all rows:

```rust
for entity in dsl.get_all_entities() {
    // process each entity
}
```

#### Count

Returns `u64`:

```rust
let count = dsl.count_of_all_entities();
```

#### By Unique Multi-Column Index

Returns `Result<{Table}, SpacetimeDSLError>` (e.g., `Result<EntityRelationship, SpacetimeDSLError>`):

```rust
let relationship = dsl.get_entity_relationship_by_parent_child_entity_id(
    &parent_id, &child_id
)?;

let module = dsl.get_module1_by_database_and_parent_id_and_name(&0, &0, "")?;
```

### Update Methods

Requires `method(update = true)` in `#[spacetimedsl::dsl]`.

The update method is generated for the primary key only. A `#[unique]` column and a `unique_index(accessor = ...)` get a getter and a deleter, but no updater: **SpacetimeDB**'s `update` lives on the primary key index, and no other index implements `PrimaryKey`.

#### By Primary Key

Returns `Result<{Table}, SpacetimeDSLError>` (e.g., `Result<Entity, SpacetimeDSLError>`):

```rust
let mut entity = dsl.get_entity_by_id(&some_entity)?;

entity.set_name("new_name".to_string());

let updated = dsl.update_entity_by_id(entity)?;
```

To change a row you found through another unique index, read it with that index's getter and write it back with the primary key method:

```rust
let mut account = dsl.get_account_by_external_id(&external_id)?;

account.set_name("new_name".to_string());

let updated = dsl.update_account_by_id(account)?;
```

#### Automatic Timestamp Refresh

On every update:

- `modified_at: Option<Timestamp>` → set to `Some(ctx.timestamp)`
- `updated_at: Option<Timestamp>` → set to `Some(ctx.timestamp)`
- `modified_at: Timestamp` → set to `ctx.timestamp`
- `updated_at: Timestamp` → set to `ctx.timestamp`

An arbitrary column marked `#[set_on_update]` follows the same rules.

#### Requirement

`update = true` requires at least one `pub` field (which generates a setter) OR a
`modified_at`/`updated_at` column or a column marked `#[set_on_update]`. Without either, there would
be nothing to update.

### Delete Methods

Requires `method(delete = true)` in `#[spacetimedsl::dsl]` (defaults to `true` if not specified).

#### By Primary Key

Returns `Result<DeletionResult, SpacetimeDSLError>`:

```rust
let result = dsl.delete_entity_by_id(&entity)?;
```

#### By Unique Column

Returns `Result<DeletionResult, SpacetimeDSLError>`:

```rust
let result = dsl.delete_identifier_by_entity_id(&entity)?;
```

#### By Non-Unique Index (Many)

Returns `Result<DeletionResult, SpacetimeDSLError>`, and takes the index's accessor, as [the get method by a non-unique index](#by-non-unique-index) does:

```rust
let result = dsl.delete_circles_by_player_id(&player)?;
```

#### DeletionResult

```rust
pub struct DeletionResult {
    pub table_name: Box<str>,
    pub one_or_multiple: OneOrMultiple,
    pub entries: Vec<DeletionResultEntry>,
    // The error which stopped the cascade: one a delete hook raised, or a broken
    // `#[disallow]` rule of a row the cascade wrote. Boxed because
    // `SpacetimeDSLError::ReferenceIntegrityViolation` holds a `DeletionResult`, so an
    // unboxed field would make both types infinitely sized.
    pub error_from_hook: Option<Box<SpacetimeDSLError>>,
}

pub struct DeletionResultEntry {
    pub table_name: Box<str>,
    pub column_name: Box<str>,
    pub strategy: OnDeleteStrategy,
    pub row_value: Box<str>,
    pub child_entries: Vec<DeletionResultEntry>,  // Nested cascade tracking
}
```

Use `result.to_csv()` to get a CSV-formatted audit trail:

```csv
entry_id, parent_entry_id, table_name, column_name, strategy, row_value
1,        0,               entity,     id,          Delete,   42
2,        1,               position,   entity_id,   Delete,   42
3,        1,               identifier, entity_id,   Delete,   42
```

Printing the result with `Display` prints the same CSV, preceded by an
`Error which stopped the cascade: <error>` line and a blank line when `error_from_hook` is `Some`.

---

## Soft Deletion

A soft deletion retires a row instead of removing it: the row stays in the table and a
marker column records that it is gone. Enable it with `method(soft_delete = true)`:

```rust
#[spacetimedsl::dsl(
    plural_accessor = archives,
    method(update = true, delete = true, soft_delete = true),
)]
#[spacetimedb::table(accessor = archive, public)]
pub struct Archive {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper(ArchiveId)]
    id: u64,

    pub label: String,

    deleted: bool,
}
```

Mentioning `soft_delete` at all — `true` or `false` — makes `delete` mandatory. Soft
deletion only says something next to a decision about whether the table removes rows at
all, and leaving `delete` to its default would hide that decision.

A singleton table is never soft-deletable: it holds one row the DSL reaches through an
injected primary key, so retiring that row would leave the table holding a row no method
can reach. For the same reason no column of a singleton may claim the marker role.

### The Marker Column

A soft-deletable table has exactly one marker column, and a table which is not
soft-deletable has none. The parser rejects either one without the other.

A column claims the role in one of three ways:

| How it claims the role                    | Required type                    |
| ----------------------------------------- | -------------------------------- |
| Named `deleted` or `removed`              | `bool`                           |
| Named `deleted_at` or `removed_at`        | `Option<spacetimedb::Timestamp>` |
| Carries `#[set_on_soft_delete]`, any name | either of the two above          |

The `bool` shape is set to `true`. The `Option<Timestamp>` shape is set to the current
timestamp, which records **when** the row was retired as well as that it was.

The marker must be private. Only DSL methods set it, and they do so internally, so it
earns a getter and no setter — a public marker would hand callers a second way to retire a
row, one which runs no hook and cascades to nothing. It is also absent from
`Create<Table>`: a new row is never born retired, so the create method fills it in.

### Generated Methods

One per index, mirroring the delete methods and returning the same
`Result<DeletionResult, SpacetimeDSLError>`:

```rust
let result = dsl.soft_delete_archive_by_id(&archive)?;       // unique index
let result = dsl.soft_delete_archives_by_label("draft")?;    // non-unique index
```

They are idempotent. A row already retired is not retired again: the many-row form filters
it out before collecting, and the one-row form returns a `DeletionResult` with no entries
rather than an error. Retiring a row leaves `updated_at` alone — the marker records the
retirement, and `updated_at` keeps meaning the last ordinary edit.

`method(delete = false, soft_delete = true)` is a table whose rows can only ever be
retired. It earns `soft_delete_*` and no `delete_*`.

### Hooks

`hook(before(soft_delete))` and `hook(after(soft_delete))` take the shape of the update
hooks, because a soft deletion writes the row rather than removing it:

```rust
pub trait BeforeArchiveSoftDeleteHook<T: WriteContext> {
    fn before_archive_soft_delete(
        dsl: &DSL<'_, T>,
        old_archive: &Archive,
        new_archive: Archive,
    ) -> Result<Archive, SpacetimeDSLError>;
}

pub trait AfterArchiveSoftDeleteHook<T: WriteContext> {
    fn after_archive_soft_delete(
        dsl: &DSL<'_, T>,
        old_archive: &Archive,
        new_archive: &Archive,
    ) -> Result<(), SpacetimeDSLError>;
}
```

The before hook receives the row about to be written and hands back the row that is
written, so it may adjust other columns in the same operation. It runs **before** the
framework writes the marker, so it cannot suppress the retirement by clearing it.

Both hooks require `method(soft_delete = true)`; declaring either on a table which is not
soft-deletable is rejected.

### Cascading

`#[foreign_key(on_soft_delete = ...)]` decides what happens to a referencing table's rows
when a referenced row is retired. See [OnDeleteStrategy](#ondeletestrategy) for the
strategies and what each requires.

```rust
#[foreign_key(
    path = self,
    table = archive,
    column = id,
    on_delete = Delete,
    on_soft_delete = SoftDelete,
)]
pub archive_id: u64,
```

Deleting an `Archive` removes its entries; retiring one retires them.

### Reading Retired Rows

`get_*`, `get_all_*` and `count_of_all_*` return retired rows like any other. The marker is
readable through its getter, so filtering is the caller's decision:

```rust
let archive = dsl.get_archive_by_id(&archive_id)?;

if *archive.get_deleted() {
    return Ok(());
}
```

There is no restore or undelete method; clearing the marker is not something the DSL
offers.

---

## Getters and Setters

All fields become private automatically when the last `#[spacetimedsl::dsl]` of a `#[spacetimedb::table]` struct is applied.

### Getters

Generated for ALL columns. Return types depend on the column type:

| Column Type              | Getter Return Type          | Example                                            |
| ------------------------ | --------------------------- | -------------------------------------------------- |
| Wrapper type             | The wrapper type (by clone) | `fn get_id(&self) -> EntityId`                     |
| Primitive type           | `&T` (by reference)         | `fn get_name(&self) -> &String`                    |
| `Option<WrapperType>`    | `Option<WrapperType>`       | `fn get_wrapped_option(&self) -> Option<EntityId>` |
| `Option<T>` (no wrapper) | `&Option<T>`                | `fn get_modified_at(&self) -> &Option<Timestamp>`  |

### Setters

Generated for `pub` (non-private) columns only:

**Vanilla SpacetimeDB:**

```rust
#[spacetimedb::table(accessor = entity, public)]
pub struct Entity {
    #[primary_key]
    id: u128,
    pub name: String,
    created_at: Timestamp,
    modified_at: Timestamp,
}
```

**With SpacetimeDSL:**

```rust
#[spacetimedsl::dsl(plural_accessor = entities, method(update = true, delete = true))]
#[spacetimedb::table(accessor = entity, public)]
pub struct Entity {
    #[primary_key]
    #[create_wrapper]
    id: u128,                 // Private — getter only

    pub name: String,         // Public — getter + setter + mut-getter

    created_at: Timestamp,    // Private — getter only
    modified_at: Timestamp,   // Private — getter only, but is internally updated by SpacetimeDSL
}

// Usage
entity.set_name("new_name".to_string());
```

### Mut-Getters

Generated for any column that also has a setter (i.e., `pub` columns), unless the column has a wrapper type:

```rust
let tags = entity.get_tags_mut();  // Returns &mut Vec<String>
tags.push("new_tag".to_string());
```

### `impl Into` Flexible Input Patterns

DSL methods and setters accept flexible input types via `impl Into`:

```rust
// A reference to a table struct auto-extracts its primary key (recommended):
dsl.get_entity_by_id(&entity)?;           // &Entity → gets id automatically

// For non-primary-key columns, use the explicit getter:
dsl.get_entity_by_id(player.get_entity_id())?;

// Setters work the same
player.set_position_id(&position);
```

---

## Disallowed Values

`#[disallow(...)]` on a column names what its value must not be. Every DSL method which writes the row refuses a value a rule forbids and fails with a `SpacetimeDSLError::Error` whose message starts with *Disallowed Value Error*:

```rust
#[spacetimedsl::dsl(plural_accessor = players, method(update = true))]
#[spacetimedb::table(accessor = player, public)]
pub struct Player {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[disallow(zero)]
    pub level: u8,

    #[disallow(decreasing)]
    pub experience: u64,

    #[disallow(increasing)]
    pub remaining_lives: u8,
}
```

| Rule         | Forbids                               | Column types                           |
| ------------ | ------------------------------------- | -------------------------------------- |
| `zero`       | the value `0`, or `Uuid::NIL`         | `u8`–`u128`, `Uuid`                    |
| `decreasing` | a write which makes the value smaller | `u8`–`u128`, `i8`–`i128`, `f32`, `f64` |
| `increasing` | a write which makes the value larger  | `u8`–`u128`, `i8`–`i128`, `f32`, `f64` |

Name several rules in one attribute, such as `#[disallow(zero, decreasing)]`.

- Every write checks the rules after its before hook: `create_<table>`, `update_<table>_by_<key>`, both paths of `upsert_<table>`, `soft_delete_*`, and each row an `on_delete = SetZero` or `SoftDelete` cascade writes. So a hook may repair a value, and a value a hook writes is checked as well.
- In a cascade, a broken rule stops the cascade like an error a hook raised: the delete or soft-delete method fails with a `SpacetimeDSLError::Error` whose message prints the `DeletionResult`, which starts with *Error which stopped the cascade:* and the rule's error.
- `create_<table>` skips `zero` on an `#[auto_inc]` column: it writes `0` there, which SpacetimeDB replaces with a value of its sequence, never `0`. A row which reaches `0` another way, such as a system user written through raw SpacetimeDB access in the table's module, cannot be written through the DSL afterwards.
- On a foreign key column, `zero` forbids a reference to no row.
- The setter of the column and the documentation of each write method name the rules.
- `decreasing` and `increasing` compare the written value with the stored one, so `create_<table>` and the insert path of `upsert_<table>`, which have no stored row, do not check them.
- `f32` and `f64` compare through `partial_cmp`: a change to or from NaN breaks both rules, while an unchanged value, NaN included, breaks neither.

A second `#[disallow]` on a column, a rule named twice and a `#[disallow]` without a rule are rejected, and so are `zero` on a column that is not `u8`–`u128` or `Uuid`, `zero` on a column whose foreign key has `on_delete = SetZero`, which writes `0` into it, `zero` on a column whose `#[creation_default(...)]` is `0` or `Uuid::NIL`, `decreasing` or `increasing` on a column that is not an integer or a float, on the primary key, which an update never changes, or on a private column, which has no setter, `decreasing` together with `increasing`, which forbid every change — remove both and make the column private instead — and `decreasing` on a column whose foreign key has `on_delete = SetZero`.

```txt
Disallowed Value Error while trying to create a row in the `player` table because `level` is `0`, which `#[disallow(zero)]` forbids!
Disallowed Value Error while trying to update the row `{ id : 7 }` in the `player` table because `level` is `0`, which `#[disallow(zero)]` forbids!
Disallowed Value Error while trying to update the row `{ id : 7 }` in the `player` table because `experience` would decrease from `10` to `5`, which `#[disallow(decreasing)]` forbids!
```

---

## Foreign Keys & Referential Integrity

### Declaration

```rust
// On the referenced table's primary key column:
#[referenced_by(path = self, table = position)]
id: u128,

// On the referencing table's foreign key column:
#[foreign_key(path = self, table = entity, column = id, on_delete = Delete)]
entity_id: u128,
```

`path`, `table` and `column` are required:

- `path` — module path: `path = self` for same module, `path = crate::module::path` for cross-module
- `table` — the accessor of the referenced **SpacetimeDB** table
- `column` — always the **primary key column** of the referenced table

The two strategy parameters follow what the referenced table does. Set `on_delete` exactly when it has a delete method, and `on_soft_delete` exactly when it is soft-deletable:

- `on_delete` — what happens to this table's rows when a referenced row is **deleted**: `Error`, `Delete`, `SoftDelete`, `SetZero`, or `Ignore`
- `on_soft_delete` — what happens to them when a referenced row is **soft-deleted**: `Error`, `SoftDelete`, or `Ignore`

A foreign key to a table with `method(delete = false)` and without `method(soft_delete = true)` sets neither: the rows it references are never removed. Create and update still check that it references a row.

`referenced_row_method = false` keeps the column from adding the method which looks up the row it references; see [Look Up the Referenced Row From a Wrapper](#look-up-the-referenced-row-from-a-wrapper).

### Pairing Requirement

Every `#[foreign_key]` needs a `#[referenced_by]` naming its table on the referenced table's primary key, and every `#[referenced_by]` needs a `#[foreign_key]` back in the table it names. A table with several foreign keys to the referenced table is named there once. Each foreign key declares a strategy for exactly the removals its referenced table performs: `on_delete` when it has a delete method, `on_soft_delete` when it is soft-deletable. The foreign keys of one table are checked one by one.

A table which neither deletes nor soft-deletes rows is paired the same way: its `#[referenced_by]` names every table with a foreign key to it, and those foreign keys set no strategy.

Tables paired across modules have to be visible to each other: a struct that a `#[foreign_key]` or a `#[referenced_by]` in another module names needs at least `pub(crate)`. A private one fails with `E0603` for its table type and its `<accessor>__TableHandle`.

Each rule is checked on its own, and a broken rule reports one error, underlined on the `table = …` of the attribute it belongs to, with what to change:

| Rule                                   | Error                                                                                                                          |
| -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| The referenced table is accepted       | *the `entity` table can't be referenced, because it has no accepted `#[spacetimedsl::dsl]`*                                    |
| The referenced table names this table  | *the `entity` table has no `#[referenced_by]` naming the `position` table*                                                     |
| A strategy can apply                   | *the `entity` table has no delete method, so `on_delete` can't apply*                                                          |
| A strategy is set                      | *the `entity` table has a delete method, so this foreign key needs `on_delete`*                                                |
| The named table is accepted            | *the `position` table can't reference the `entity` table, because the `position` table has no accepted `#[spacetimedsl::dsl]`* |
| The named table has a foreign key back | *the `position` table has no `#[foreign_key]` referencing the `entity` table*                                                  |

The first four are checked on each `#[foreign_key]`, the last two on each `#[referenced_by]`. Soft deletion is checked the same way, with *isn't soft-deletable*, *is soft-deletable* and `on_soft_delete`.

```txt
error[E0277]: the `entity` table has a delete method, so this foreign key needs `on_delete`
  --> src/position.rs:14:49
   |
14 |     #[foreign_key(path = crate::entity, table = entity, column = id)]
   |                                                 ^^^^^^ add `on_delete = …`, or add `delete = false` to the `entity`'s `#[dsl(method(...))]`
   |
   = note: `on_delete` takes `Error`, `Delete`, `SoftDelete`, `SetZero` or `Ignore`
```

### `path` Parameter

- `path = self` — reference within the same module
- `path = crate` — reference at the crate root
- `path = crate::entity` — reference in a specific module

### OnDeleteStrategy

**`Error`** — Prevent deletion if referenced:

- Available for all column types
- Deletion fails with `ReferenceIntegrityViolation` error
- No rows are deleted

**Important:** You MUST return the error from the reducer or procedure, otherwise deletions which occurred before the integrity violation will still be committed by **SpacetimeDB**. Always use `?` to propagate errors, never silently ignore them.

**`Delete`** — Cascade delete referencing rows:

- Available for all column types
- First checks if any cascade would hit an `Error` strategy; if so, fails entirely
- All-or-nothing: either all deletes succeed or none happen
- Requires `method(delete = true)` on the referencing table's `#[spacetimedsl::dsl]`

**`SoftDelete`** — Retire the referencing rows instead of removing them:

- Available for all column types
- Requires `method(soft_delete = true)` on the **referencing** table, because it writes that table's marker column
- Allowed in `on_delete` and in `on_soft_delete`: a referenced row that is deleted outright may still only retire the rows which reference it
- Rows already retired are skipped, so the cascade is idempotent
- Cascades further, through the soft entry points of the retired rows' own referencing tables

**`SetZero`** — Set foreign key column to the value that references no row:

- Unsigned integers (`u8`–`u128`) are set to `0`, `Uuid` to `Uuid::NIL`; any other column type is rejected
- Create and update treat `0` and `Uuid::NIL` as referencing no row, so a row holding either passes the reference integrity check
- Requires `method(update = true)` on the referencing table's `#[spacetimedsl::dsl]`
- Requires the foreign key column to be `pub` (so a setter exists)
- Not allowed on a primary key column, whose cleared value would move the row to another key, nor on a `#[unique]` column or a column of a unique multi-column index, where a second cleared row would repeat the value
- Clearing the column is an update of the referencing row: its [`before_update` and `after_update` hooks](#during-a-cascading-delete) run around the write, and its `#[set_on_update]` column is set, as in `update_<table>_by_<key>`

**`Ignore`** — Allow dangling references:

- Available for all column types
- Creates dangling references (referenced value no longer exists)
- Integrity only enforced on create/update, not on delete
- Use only for audit logs or append-only tables

`on_soft_delete` takes only `Error`, `SoftDelete` and `Ignore`. `Delete` is rejected because retiring a row must not physically remove the rows which reference it, and `SetZero` because soft deletion preserves the row, so clearing the foreign key column would destroy exactly what the retirement preserved.

### Example: Full Foreign Key Setup

```rust
#[spacetimedsl::dsl(plural_accessor = entities, method(update = true, delete = true))]
#[spacetimedb::table(accessor = entity, public)]
pub struct Entity {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper(EntityId)]
    #[referenced_by(path = self, table = circle)]
    #[referenced_by(path = self, table = food)]
    id: i32,

    pub x: f32,
    pub y: f32,
    pub mass: i32,
}

#[spacetimedsl::dsl(plural_accessor = circles, method(update = true, delete = true))]
#[spacetimedb::table(accessor = circle, public)]
pub struct Circle {
    #[primary_key]
    #[use_wrapper(EntityId)]
    #[foreign_key(path = self, table = entity, column = id, on_delete = Delete)]
    entity_id: i32,

    #[index(btree)]
    #[use_wrapper(PlayerId)]
    #[foreign_key(path = self, table = player, column = id, on_delete = Delete)]
    pub player_id: i32,

    pub direction_x: f32,
    pub direction_y: f32,
}
```

### Self-Referencing Tables

```rust
#[spacetimedsl::dsl(plural_accessor = entities, method(update = true, delete = true))]
#[spacetimedb::table(accessor = entity, public)]
pub struct Entity {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    #[referenced_by(path = self, table = entity)]
    id: u128,

    #[index(btree)]
    #[use_wrapper(EntityId)]
    #[foreign_key(path = self, table = entity, column = id, on_delete = SetZero)]
    pub parent_entity_id: u128,
}
```

`parent_entity_id` references its own table, so `EntityId` gets `get_entities_by_parent_entity_id(&dsl)` - the children of an entity - rather than `get_entities(&dsl)`.

### Multiple Foreign Keys to Same Table

```rust
#[spacetimedsl::dsl(
    plural_accessor = entity_relationships,
    method(update = true, delete = true),
    unique_index(accessor = parent_child_entity_id),
)]
#[spacetimedb::table(
    accessor = entity_relationship,
    index(
        accessor = parent_child_entity_id,
        btree(columns = [
            parent_entity_id,
            child_entity_id
        ]),
    ),
    public,
)]
pub struct EntityRelationship {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u128,

    #[index(btree)]
    #[use_wrapper(EntityId)]
    #[foreign_key(path = crate::entity, table = entity, column = id, on_delete = Error)]
    parent_entity_id: u128,

    #[index(btree)]
    #[use_wrapper(EntityId)]
    #[foreign_key(path = crate::entity, table = entity, column = id, on_delete = Delete)]
    child_entity_id: u128,
}
```

Both columns reference `entity`, so `EntityId` gets `get_entity_relationships_by_parent_entity_id(&dsl)` and `get_entity_relationships_by_child_entity_id(&dsl)`.

### Look Up Referencing Rows From a Wrapper

Every `#[foreign_key]` column with a single-column index adds a method to its `#[use_wrapper]` type, which looks up the rows referencing one value of that wrapper; the next section describes the method for the other direction. You do not have
to add anything.

```rust
// Position has `#[unique] #[use_wrapper(EntityId)] #[foreign_key(… table = entity …)] entity_id`:
let position: Position = entity.get_id().get_position(&dsl)?;

// Circle has `#[index(btree)] #[use_wrapper(PlayerId)] #[foreign_key(… table = player …)] player_id`:
let circles: Vec<Circle> = player.get_id().get_circles(&dsl);
```

- A unique column (`#[primary_key]` or `#[unique]`) adds `get_{table}`. It returns `Result<Row, SpacetimeDSLError>`, like `dsl.get_{table}_by_{column}(...)`.
- A non-unique column (`#[index]`) adds `get_{plural}`. It returns a `Vec<Row>`.
  - Note that the `dsl.get_{plural}_by_{index}(...)` returns an `impl Iterator` rather than a `Vec`, which is preferred because it avoids allocating a `Vec` unnecessarily. This is because the method creates an internal `ReadOnlyDSL` which that iterator would borrow.
- Two or more columns of one table reference the same table, or a column references its own table: each method takes the full name of the DSL method it calls, for example `get_entity_relationships_by_parent_entity_id`.
- Multi-column indices and the foreign key columns of singleton tables add no method.
- Pass `&dsl` from a reducer or `&read_only_dsl` from a view.

### Look Up the Referenced Row From a Wrapper

Every `#[foreign_key]` column besides the primary key also adds a method to the wrapper type of its own table's primary key. The method looks up the row the column of the row with that key references:

```rust
// Alliance has `#[use_wrapper(ServerId)] #[foreign_key(… table = server …)] server_id`,
// Server has `#[use_wrapper(SeasonId)] #[foreign_key(… table = season …)] season_id`:
let max_alliance_level = alliance.get_server_id().get_season(&dsl)?.get_max_alliance_level();

// instead of
let server = dsl.get_server_by_id(alliance.get_server_id())?;
let max_alliance_level = dsl.get_season_by_id(server.get_season_id())?.get_max_alliance_level();
```

- The method is `get_<referenced table>` and returns `Result<Row, SpacetimeDSLError>`: a `NotFoundError` when no row has the key, or when the column holds `0` or `Uuid::NIL`, which reference no row.
- When a table references the same table through several columns, or references itself, each method takes the name of its column without its `_<primary key>` or `_id` suffix: `parent_entity_id` adds `get_parent_entity`. A unique foreign key to the own table therefore gets both `get_<table>_by_<column>`, the row which references this one, and `get_<column stem>`, the row this one references.
- The return type names the row as `<path::<table>__TableHandle as ::spacetimedb::Table>::Row`, the type SpacetimeDB generates for the referenced table: the foreign key names the table, not its struct. Its value is the table's struct.
- A foreign key on the primary key adds no such method, and neither does a singleton, whose injected primary key has no wrapper type, nor a struct with several `#[dsl]` attributes, whose tables share the wrapper type.
- The documentation of each method says which column it follows, so its direction is clear although both directions share the `get_` prefix.
- `#[foreign_key(..., referenced_row_method = false)]` switches the method of one column off. It is rejected where the table adds none: on a foreign key on the primary key and on a singleton.

#### When Two Methods Take the Same Name

The methods of both directions share the wrapper types, so two of them can take the same name, which rustc rejects as *duplicate definitions with name `get_…`* (E0592):

- Two tables reference each other through unique foreign keys: `player_account.player_character_id` and `player_character.player_account_id` add `get_player_account` to `PlayerCharacterId` and `get_player_character` to `PlayerAccountId`, once in each direction.
- Two tables share a primary key wrapper and reference the same table, such as `circle` and `food`, both keyed by `EntityId`, with a `player_id` each: both add `get_player` to `EntityId`.
- A method you wrote on the wrapper type yourself has the name already.

Add `referenced_row_method = false` to the `#[foreign_key]` whose method for the referenced row you do not need:

```rust
#[foreign_key(path = crate::character, table = player_character, column = id, referenced_row_method = false)]
```

Within one table, SpacetimeDSL reports two foreign key columns whose methods would take the same name itself, such as `owner_id` and `owner` referencing the same table.

### Generated Documentation

The generated code documents the relationships it acts on:

- `create_<table>`, `update_<table>_by_<key>` and `upsert_<table>` list under *Foreign keys* each foreign key column they check, the table it has to reference, and the value (`0`, `Uuid::NIL`) which references no row.
- The delete and soft-delete methods of a table with `#[referenced_by]` list under *Cascade* the tables whose `on_delete` or `on_soft_delete` strategies they run.
- The getter and the setter of a foreign key column name the column and table it references, and its `on_delete` and `on_soft_delete` strategies.
- The struct gets *Foreign keys of the `<table>` table* and *Tables referencing the `<table>` table* appended to its own documentation.

### Critical Rule

Foreign keys and referential integrity are enforced ONLY via DSL methods. Never bypass the DSL:

```rust
// WRONG — breaks referential integrity:
ctx.db.position().insert(Position { ... });
dsl.ctx().db.position().entity_id().delete(&id);

// RIGHT — enforces FK checks:
dsl.create_position(CreatePosition { ... })?;
dsl.delete_position_by_id(&position)?;
```

You MUST return the error from the reducer or procedure, otherwise deletions which occurred before an integrity violation will still be committed by **SpacetimeDB**. Always use `?` to propagate errors, never silently ignore them.

---

## Unique Multi-Column Indices

### Declaration

The `unique_index(accessor = ...)` in `#[spacetimedsl::dsl]` gives the accessor of a **SpacetimeDB** `index(accessor = ...)` of the same table:

- **Over several columns:** a B-tree or a hash index. An index over one column is made unique by `#[unique]` on its column instead, which the refusal of such an index says.
- **As an identifier:** a string, such as the canonical `name = "..."` that the `index(...)` may also have, is rejected with the accessor to write where it names an index, and with the accessors of the table's indices over several columns otherwise.
- **Once each, of an index the table has:** an unknown accessor is rejected with the accessors of the table's indices over several columns, and naming the same index twice is rejected as well.

For example:

```rust
#[spacetimedsl::dsl(
    plural_accessor = entity_relationships,
    method(update = true, delete = true),
    unique_index(accessor = parent_child_entity_id)
)]
#[spacetimedb::table(
    accessor = entity_relationship,
    index(accessor = parent_child_entity_id, btree(columns = [parent_entity_id, child_entity_id])),
    public,
)]
pub struct EntityRelationship {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u128,

    #[index(btree)]
    #[use_wrapper(EntityId)]
    parent_entity_id: u128,

    #[index(btree)]
    #[use_wrapper(EntityId)]
    child_entity_id: u128,
}
```

`unique_index(name = ...)` is its deprecated form: it means the same, gets a deprecation warning, and a later release removes it.

### Generated Methods

```rust
// Get one (unique — returns Result, not iterator)
dsl.get_entity_relationship_by_parent_child_entity_id(&parent_id, &child_id)?;

// No update method — update through the primary key instead
dsl.update_entity_relationship_by_id(relationship)?;

// Delete one
dsl.delete_entity_relationship_by_parent_child_entity_id(&parent_id, &child_id)?;
```

### Uniqueness Enforcement

On create and update, the DSL checks if a row with the same multi-column values already exists. If so, it returns a `UniqueConstraintViolation` error.

### Critical Rule

Like foreign keys, uniqueness is only enforced via DSL methods. Bypassing the DSL with raw **SpacetimeDB** calls skips the uniqueness check.

---

## Hooks System

### Declaration

```rust
#[spacetimedsl::dsl(
    plural_accessor = attributes,
    method(update = true, delete = true),
    hook(
        before(
            insert,
            update,
            delete,
        ),
        after(
            insert,
            update,
            delete,
        ),
    ),
)]
#[spacetimedb::table(accessor = attribute, public)]
pub struct Attribute {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u128,

    pub value: String,
}
```

### Hook Function Naming

Pattern: `{before|after}_{table}_{insert|send|update|delete|soft_delete}`, where `send` is an [outbox](#outboxes)'s in the place of `insert`

Examples: `before_attribute_insert`, `before_shipment_request_send`, `after_player_update`, `before_entity_delete`, `after_archive_soft_delete`

### The `#[spacetimedsl::hook]` Attribute

Apply `#[spacetimedsl::hook]` (or `#[hook]` with prelude) to each hook function. This attribute automatically adds the generic `T: Context<T>` to the function signature and implements the trait generated by the `#[spacetimedsl::dsl]`.

### Hook Signatures

In these signatures, `{Struct}` is the table's struct, whose name can differ from `{Table}`, the table's accessor in PascalCase.

**before_insert** — Can modify or validate the create request before insertion, may return an error to abort:

`fn before_{table}_insert(dsl: &DSL<'_, T>, create: Create{Table}) -> Result<Create{Table}, SpacetimeDSLError>`

(e.g., `fn before_attribute_insert(dsl: &DSL<'_, T>, create: CreateAttribute) -> Result<CreateAttribute, SpacetimeDSLError>`)

Where the table asks for no column, such as where each one has a `#[creation_default(...)]`, `Create{Table}` has no field, and `create_{table}` takes it only because of this hook.

On a [`singleton(with_default)`](#singletons-with-a-default-exactly-one-row) table there is no `Create{Table}` struct, so this hook takes and returns the row itself:

`fn before_{table}_insert(dsl: &DSL<'_, T>, new_{table}: {Struct}) -> Result<{Struct}, SpacetimeDSLError>`

**after_insert** — React to a newly inserted row:

`fn after_{table}_insert(dsl: &DSL<'_, T>, row: &{Struct}) -> Result<(), SpacetimeDSLError>`

(e.g., `fn after_attribute_insert(dsl: &DSL<'_, T>, row: &Attribute) -> Result<(), SpacetimeDSLError>`)

**before_send** and **after_send** — An [outbox](#outboxes)'s, in the place of `before_insert` and `after_insert`, with `Send{Table}` in the place of `Create{Table}`:

`fn before_{table}_send(dsl: &DSL<'_, T>, send: Send{Table}) -> Result<Send{Table}, SpacetimeDSLError>`

`fn after_{table}_send(dsl: &DSL<'_, T>, row: &{Struct}) -> Result<(), SpacetimeDSLError>`

**before_update** — Can modify or validate the new row before update, may return an error to abort:

`fn before_{table}_update(dsl: &DSL<'_, T>, old: &{Struct}, new: {Struct}) -> Result<{Struct}, SpacetimeDSLError>`

(e.g., `fn before_attribute_update(dsl: &DSL<'_, T>, old: &Attribute, new: Attribute) -> Result<Attribute, SpacetimeDSLError>`)

**after_update** — React to an update:

`fn after_{table}_update(dsl: &DSL<'_, T>, old: &{Struct}, new: &{Struct}) -> Result<(), SpacetimeDSLError>`

(e.g., `fn after_attribute_update(dsl: &DSL<'_, T>, old: &Attribute, new: &Attribute) -> Result<(), SpacetimeDSLError>`)

**before_delete** — Validate before deletion, may return an error to abort:

`fn before_{table}_delete(dsl: &DSL<'_, T>, row: &{Struct}) -> Result<(), SpacetimeDSLError>`

(e.g., `fn before_attribute_delete(dsl: &DSL<'_, T>, row: &Attribute) -> Result<(), SpacetimeDSLError>`)

**after_delete** — React to deletion:

`fn after_{table}_delete(dsl: &DSL<'_, T>, row: &{Struct}) -> Result<(), SpacetimeDSLError>`

(e.g., `fn after_attribute_delete(dsl: &DSL<'_, T>, row: &Attribute) -> Result<(), SpacetimeDSLError>`)

### Error Handling in Hooks

- **before hooks**: Returning an error aborts the operation — no database changes happen
- **after hooks**: Returning an error propagates but the database change already happened. Always use `?` to propagate errors from hooks so that **SpacetimeDB** doesn't commit the transaction.

#### During a Cascading Delete

A `before_delete` or `after_delete` hook also runs when the row is deleted by a cascade, that
is when a referenced row is deleted and this table's `#[foreign_key(… on_delete = Delete)]`
removes the referencing rows.

Likewise, a `before_update` or `after_update` hook runs when a cascade clears this table's
`#[foreign_key(… on_delete = SetZero)]` column, because that writes the row. Both hooks
receive the row as it was and the row with the column set to `0`, so a hook can tell this
update apart by comparing the column in the two.

If a hook returns an error there, the cascade stops and the delete method that started it
returns an error. The hook's own error is carried on the `DeletionResult` as
`error_from_hook`, and `Display` prints it above the CSV:

```txt
Error which stopped the cascade: this lock holder is locked

entry_id, parent_entry_id, table_name, column_name, strategy, row_value,
1,        0,               lock_holder, group_id,   Delete,   7
```

A `#[disallow]` rule which a row written by the cascade breaks stops it the same way; see [Disallowed Values](#disallowed-values).

Rows deleted before the hook refused are not rolled back by SpacetimeDSL. Return the error
from your reducer so SpacetimeDB rolls the transaction back.

### Hook-Method Compatibility

- `before_update`/`after_update` hooks require `method(update = true)`
- `before_delete`/`after_delete` hooks require `method(delete = true)`
- `before_soft_delete`/`after_soft_delete` hooks require `method(soft_delete = true)`
- `before_insert`/`after_insert` hooks always allowed, since `create_{table}` always exists, apart from an [outbox](#outboxes), which takes `before_send`/`after_send` in their place, and no other hooks

### Location Requirement

Hook functions must be defined in the same module as the table definition.

---

## Error Handling

### SpacetimeDSLError Variants

```rust
pub enum SpacetimeDSLError {
    /// Generic error with message
    Error(String),

    /// Row not found during get/update/delete
    NotFoundError {
        table_name: Box<str>,
        column_names_and_row_values: Box<str>,
    },

    /// Unique constraint violated on create, send or update, or several rows found through a
    /// unique multi-column index on get or delete
    UniqueConstraintViolation {
        table_name: Box<str>,
        action: Action,          // Create, Send, Get, Update, Delete
        error_from: ErrorFrom,   // SpacetimeDB or SpacetimeDSL
        one_or_multiple: OneOrMultiple,
        column_names_and_row_values: Box<str>,
    },

    /// Auto-increment counter overflow
    AutoIncOverflow {
        table_name: Box<str>,
    },

    /// Foreign key constraint violated
    ReferenceIntegrityViolation(ReferenceIntegrityViolationError),
}
```

### Conversion Chain

`SpacetimeDSLError` implements `Display`, `Error`, and `From<SpacetimeDSLError> for String`. This means:

- Reducers can return `Result<(), SpacetimeDSLError>` because **SpacetimeDB** expects `Result<(), impl Into<String>>`
- The `From<SpacetimeDSLError> for String` impl calls `.to_string()` (the `Display` impl)
- This is why `Result<(), SpacetimeDSLError>` works instead of `Result<(), String>`

### Recommended Pattern: `?` Propagation

```rust
#[reducer]
pub fn my_reducer(ctx: &ReducerContext) -> Result<(), SpacetimeDSLError> {
    let dsl = dsl(ctx);

    let entity = dsl.create_entity()?;

    let position = dsl.get_position_by_entity_id(&entity)?;

    dsl.delete_entity_by_id(&entity)?;

    Ok(())
}
```

### Refusing With `err!`

`err!` is the shortcut for `Err(SpacetimeDSLError::Error(…))`. It builds the message like `format!`, inline arguments included, and a single argument which is not a literal becomes the whole message through `ToString`:

```rust
if level > MAXIMUM_LEVEL {
    return err!("Level {level} is above the maximum of {MAXIMUM_LEVEL}");
}

return err!(LOCKED_MESSAGE);
```

It evaluates to the `Err`, so return it or let it end a function.

### Explicit Matching for ReferenceIntegrityViolation

```rust
match dsl.delete_entity_by_id(&entity) {
    Ok(deletion_result) => {
        log::info!("Deleted:\n{}", deletion_result.to_csv());
    }
    Err(SpacetimeDSLError::ReferenceIntegrityViolation(err)) => {
        log::warn!("Cannot delete: referenced by other tables");
        // err contains the DeletionResult showing what would be affected
        log::warn!("Affected rows:\n{}", err.deletion_result.to_csv());
        // The DeletionResult also carries `error_from_hook`, the error which stopped the
        // cascade, if one did: one a delete hook of a referencing table raised, or a broken
        // `#[disallow]` rule of a row the cascade wrote.
        log::warn!("Affected rows and any error which stopped the cascade:\n{}", err.deletion_result);
        // Still return error, otherwise the transaction will be committed and the integrity violation will be ignored!
        return Err(e);
    }
    Err(e) => return Err(e),
}
```

### Example Error Messages

**NotFoundError:**

```txt
Not Found Error while trying to find a row in the `position` table with `{ entity_id : 1 }`!
```

**UniqueConstraintViolation (from SpacetimeDB):**

```txt
Unique Constraint Violation Error while trying to create a row in the `user` table! Unfortunately SpacetimeDB doesn't provide more information, so here are the unique columns and the values handed to SpacetimeDB: `{ id : 0, email : alice@example.com }`.
```

**UniqueConstraintViolation (from SpacetimeDSL — multi-column):**

```txt
Unique Constraint Violation Error while trying to create a row in the `entity_relationship` table because of `{ parent_entity_id : 1, child_entity_id : 2 }`!
```

**AutoIncOverflow:**

```txt
Auto Inc Overflow Error on the `entity` table! Unfortunately SpacetimeDB doesn't provide more information.
```

**ReferenceIntegrityViolation (on create/update):**

```txt
Reference Integrity Violation Error while trying to create a row in the `position` table because of `{ entity_id : 1 }`!
```

**ReferenceIntegrityViolation (on delete):**

```txt
Reference Integrity Violation Error while trying to delete a row in the `entity` table because of:

entry_id, parent_entry_id, table_name, column_name, strategy, row_value,
1,        0,               circle,     entity_id,   Error,    42
```

**Delete with a hook that refused during the cascade:**

```txt
Delete One Error: An error occurred after changing the database state! If the reducer running this doesn't return an error, the state changes are persisted and you have problems now! Here is the deletion result: Error which stopped the cascade: this lock holder is locked

entry_id, parent_entry_id, table_name, column_name, strategy, row_value,
1,        0,               lock_holder, group_id,   Delete,   7
```

---

## Generated Names Reference

The generated names follow these patterns, in which `{table}` is the table's accessor, `{plural}` its plural accessor, `{Table}` the PascalCase form of its accessor, `{column}` a column's name, `{Column}` its PascalCase form, and `{index}` an index's accessor.

### Method Naming Patterns

| Operation                                   | Method Name Pattern                 | Example                                                       |
| ------------------------------------------- | ----------------------------------- | ------------------------------------------------------------- |
| Create                                      | `create_{table}()`                  | `create_entity()`                                             |
| Send through an [outbox](#outboxes)         | `send_{table}()`                    | `send_shipment_request()`                                     |
| Get by primary key or unique column         | `get_{table}_by_{column}()`         | `get_entity_by_id()`                                          |
| Get by unique multi-column index            | `get_{table}_by_{index}()`          | `get_entity_relationship_by_parent_child_entity_id()`         |
| Get by non-unique index (many)              | `get_{plural}_by_{index}()`         | `get_positions_by_player_id()`                                |
| Get all                                     | `get_all_{plural}()`                | `get_all_entities()`                                          |
| Count all                                   | `count_of_all_{plural}()`           | `count_of_all_entities()`                                     |
| Update by primary key                       | `update_{table}_by_{column}()`      | `update_entity_by_id()`                                       |
| Delete by primary key or unique column      | `delete_{table}_by_{column}()`      | `delete_entity_by_id()`                                       |
| Delete by unique multi-column index         | `delete_{table}_by_{index}()`       | `delete_entity_relationship_by_parent_child_entity_id()`      |
| Delete by non-unique index (many)           | `delete_{plural}_by_{index}()`      | `delete_positions_by_player_id()`                             |
| Soft-delete by primary key or unique column | `soft_delete_{table}_by_{column}()` | `soft_delete_ticket_by_id()`                                  |
| Soft-delete by unique multi-column index    | `soft_delete_{table}_by_{index}()`  | `soft_delete_entity_relationship_by_parent_child_entity_id()` |
| Soft-delete by non-unique index (many)      | `soft_delete_{plural}_by_{index}()` | `soft_delete_tickets_by_priority()`                           |
| Get a singleton's row                       | `get_{table}()`                     | `get_game_config()`                                           |
| Update a singleton's row                    | `update_{table}()`                  | `update_game_config()`                                        |
| Write a singleton's row, with a default     | `upsert_{table}()`                  | `upsert_world_settings()`                                     |
| Delete a singleton's row                    | `delete_{table}()`                  | `delete_game_config()`                                        |

A unique column, also one paired with an `index(...)` of `#[table]` on it alone, takes the column's name, as [By Unique Column](#by-unique-column) says; every other index takes its accessor, as [By Non-Unique Index](#by-non-unique-index) says.

### Struct Naming Patterns

| Type                   | Pattern           | Example                                                            |
| ---------------------- | ----------------- | ------------------------------------------------------------------ |
| Create argument struct | `Create{Table}`   | `CreateEntity`, `CreatePosition`, `CreateUser`, `CreateGameConfig` |
| Send argument struct   | `Send{Table}`     | `SendShipmentRequest`, on an [outbox](#outboxes)                   |
| Wrapper type (default) | `{Table}{Column}` | `EntityObjId`, `PositionId`, `UserProfilePublicId`, `TaskOwnerId`  |
| Wrapper type (custom)  | User-specified    | `EntityId`, `PlayerId`, `CircleId`, `CleanupJobScheduledId`        |
| Table type             | `{Table}Table`    | `EntityTable`, `PositionTable`, `UserTable`, `GameConfigTable`     |

The table type is `#[doc(hidden)]` and as visible as its struct: the tables on the other side of a table's foreign keys reach it through its table type. A struct named like the table type of its own table, such as `struct EntityTable` with `accessor = entity`, is rejected, and any other item of that name in the table's module fails to compile.

### Hook Trait Naming Patterns

| Hook               | Trait Name Pattern            | Example                         |
| ------------------ | ----------------------------- | ------------------------------- |
| Before insert      | `Before{Table}InsertHook`     | `BeforeEntityInsertHook`        |
| After insert       | `After{Table}InsertHook`      | `AfterEntityInsertHook`         |
| Before send        | `Before{Table}SendHook`       | `BeforeShipmentRequestSendHook` |
| After send         | `After{Table}SendHook`        | `AfterShipmentRequestSendHook`  |
| Before update      | `Before{Table}UpdateHook`     | `BeforeEntityUpdateHook`        |
| After update       | `After{Table}UpdateHook`      | `AfterEntityUpdateHook`         |
| Before delete      | `Before{Table}DeleteHook`     | `BeforeEntityDeleteHook`        |
| After delete       | `After{Table}DeleteHook`      | `AfterEntityDeleteHook`         |
| Before soft delete | `Before{Table}SoftDeleteHook` | `BeforeEntitySoftDeleteHook`    |
| After soft delete  | `After{Table}SoftDeleteHook`  | `AfterEntitySoftDeleteHook`     |

### Cross-Module Usage

DSL methods are inherent `pub fn`s on `DSL<T>` — no traits to import if the prelude is imported. In multi-module projects, import only method argument structs, wrapper types, and table structs:

```rust
use crate::entity::{EntityId, CreateEntityRelationship};

use crate::component::position::{CreatePosition, PositionId};
```

---

## Expanded Code Example

Given this user code:

```rust
#[spacetimedsl::dsl(plural_accessor = configs, method(update = false))]
#[spacetimedb::table(accessor = config, public)]
pub struct Config {
    #[primary_key]
    #[create_wrapper]
    id: i32,
    world_size: i64,
}
```

The macro generates (simplified — key parts only):

### Wrapper Type

```rust
#[derive(spacetimedb::SpacetimeType, Default, Clone, PartialEq, PartialOrd)]
pub struct ConfigId {
    id: i32,
}

impl spacetimedsl::Wrapper<i32> for ConfigId {
    fn new(value: i32) -> ConfigId { ConfigId { id: value } }
    fn value(&self) -> i32 { self.id.clone() }
}

impl std::fmt::Display for ConfigId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.id)
    }
}
```

### Create Struct and Method

```rust
pub struct CreateConfig {
    pub id: i32,        // Not auto_inc, so included
    pub world_size: i64, // Not a timestamp, so included
}

impl<T: spacetimedsl::WriteContext> crate::spacetimedsl::DSL<'_, T> {
    pub fn create_config(&self, request: CreateConfig) -> Result<Config, SpacetimeDSLError> {
        // Validates unique constraints, inserts via SpacetimeDB, wraps errors
    }
}
```

### Get Method

```rust
impl<T: spacetimedsl::WriteContext> crate::spacetimedsl::DSL<'_, T> {
    pub fn get_config_by_id(&self, id: impl Into<ConfigId>) -> Result<Config, SpacetimeDSLError> {
        let id = Into::<ConfigId>::into(id);
        match self.db().config().id().find(id.value()) {
            Some(config) => Ok(config),
            None => Err(SpacetimeDSLError::NotFoundError {
                table_name: "config".into(),
                column_names_and_row_values: format!(
                    "{{ id : {} }}",
                    crate::spacetimedsl::written_message_value!(id.value())
                )
                .into(),
            }),
        }
    }
}
```

### Getter Methods

```rust
impl Config {
    pub fn get_id(&self) -> ConfigId { ConfigId::new(self.id.clone()) }
    pub fn get_world_size(&self) -> &i64 { &self.world_size }
}
```

---

## Common Mistakes & Pitfalls

### **SpacetimeDB** API Mistakes

| Mistake                                              | Fix                                                                                |
| ---------------------------------------------------- | ---------------------------------------------------------------------------------- |
| `ctx.db.player().find(id)`                           | Use DSL methods like `dsl.get_player_by_id(PlayerId::new(id))?`                    |
| `&mut ReducerContext`                                | `&ReducerContext` — always an immutable reference                                  |
| `ScheduleAt::At(time)`                               | `ScheduleAt::Time(time)` — wrong variant name                                      |
| `#[spacetimedb::table(accessor = t, schedule(...))]` | `#[spacetimedb::table(accessor = t, scheduled(...))]` — `scheduled` not `schedule` |
| Network/filesystem in reducer                        | Use procedures instead — sandbox violation                                         |
| Panic for expected errors                            | Return `Result<(), SpacetimeDSLError>` — WASM instance destroyed otherwise         |

### DSL-Specific Mistakes

| Mistake                                                | Fix                                                                                         |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------- |
| Bypassing DSL: `ctx.db.table().insert(...)`            | Use `dsl.create_table(...)` — raw access breaks FK/unique checks                            |
| `dsl.ctx().db.table().insert(...)`                     | Still bypasses DSL — use DSL methods exclusively                                            |
| Wrong hook name: `before_entity_create`                | Correct: `before_entity_insert`                                                             |
| Missing `#[referenced_by]` for a `#[foreign_key]`      | Every foreign key needs a matching `referenced_by` on the referenced PK                     |
| Missing `#[foreign_key]` for a `#[referenced_by]`      | Every referenced table needs a matching `foreign_key` on the referencing table              |
| A foreign key without `on_delete` to a deletable table | Set `on_delete`; each foreign key reacts to every removal its referenced table performs     |
| A private struct paired with a table in another module | Make the struct `pub(crate)`; tables paired across modules have to be visible to each other |
| `update = true` without pub fields or timestamp        | Add a `pub` field or `modified_at`/`updated_at` column                                      |
| Omitting `update` parameter entirely                   | Compilation error — `update` is required (unlike `delete` which defaults to `true`)         |
| Passing raw numeric where wrapper expected             | Use `EntityId::new(42)` or `entity.get_id()`                                                |
| Using `read_only_dsl` in a reducer                     | `read_only_dsl` is for views only — use `dsl` for reducers                                  |
| Missing `column` param in `#[foreign_key]`             | `column` is always required — name the PK column of the referenced table                    |

---

## Editing Behavior

When modifying **SpacetimeDSL** code:

- Make the smallest change necessary
- Do NOT touch unrelated files, configs, or dependencies
- Do NOT invent new **SpacetimeDSL** APIs — use only what exists in this reference
- Do NOT add restrictions the prompt did not ask for
- Always use DSL methods — never bypass with raw **SpacetimeDB** calls
- Use `Result<(), SpacetimeDSLError>` as the reducer return type
