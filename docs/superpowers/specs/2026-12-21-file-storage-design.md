# File Storage

A spec of #208, after [outboxes](2026-12-21-outboxes-design.md), for [#211](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/211). **SpacetimeDSL** 0.30.0 releases it with the other specs of #208.

## Why

- **SpacetimeDB** 2.19.0 brought file storage, from its pull request [#6725](https://github.com/clockworklabs/SpacetimeDB/pull/6725): a module creates, copies and deletes files through `ctx.files()`, and clients upload and download them over HTTP. A `FileId` names a file, and a `FileRef` is the capability to read it.
- A `#[dsl]` table takes most file columns today, as [the spike](#the-spike) showed, but a `FileRef` primary key fails inside the expansion, hooks can't reach the files, and messages print a `FileRef`'s read secret.
- #208 gives every feature its floor: **SpacetimeDSL** accepts what **SpacetimeDB** accepts, the generated code compiles and works, and what can't work is refused with a diagnostic that names the fix.

## Facts Found

- **`FileId(pub u128)`:** has `Default`, and its `Display` and `Debug` print its hex, which grants nothing.
- **`FileRef { id, read_secret }`:** has no `Default`.
  - Its `Display` prints the id and the secret, 64 hex digits, as the download URL does. Its `Debug` hides the secret: `FileRef { id: FileId(…), .. }`.
  - It orders by its secret, so a btree range over a `FileRef` column doesn't follow the files' ids. **SpacetimeDB**'s docs recommend `FileId` for keys and indexes.
- **Keys:** both types work as `#[primary_key]`, `#[unique]`, `#[index(btree)]` and `#[index(hash)]`, but not as `#[auto_inc]` or `#[index(direct)]`, which **SpacetimeDB** refuses itself.
- **`ctx.files()`:**
  - On `ReducerContext`, and on `TxContext` through its `Deref`, it gives `spacetimedb::files::Files`: `create`, at most 16 MiB per file and 64 MiB per transaction by default, `copy`, `delete`, `id`, `reference` and `metadata`.
  - On the view contexts, it gives `ReadonlyFiles`: `id`, `metadata` and `reference`.
  - A procedure reaches it inside `with_tx`.
- **Uploads and deletions** come over HTTP, decided by the lifecycle reducers `allow_file_upload(UploadRequest)` and `allow_file_delete(FileId)`. The CLI has no command for them.
- **Native builds:** the file calls are stubs that fail. `create`, `copy` and `delete` return an error, and `id`, `reference` and `metadata` panic.
- **SpacetimeDSL today:**
  - Wrappers are required on primary keys, foreign keys and `#[auto_gen]` columns only. A created wrapper implements `Default` through the wrapped type's, and nothing that the DSL generates calls it.
  - The messages of not found, unique violations, reference integrity and `#[disallow]` print lookup values through `Display`. Deletion results print the wrapper, whose `Display` uses `Debug`.
  - Hooks are implemented for every `T: WriteContext`, which has no `files()`.
- **The module's environment:** a field of `#[spacetimedb::env]` is a `String`, an enum deriving `EnvironmentValue`, whose unit variants map to strings through `#[env(value = "...")]`, or an `Option` of either.
- **`Debug` of other key types:** an `Identity` prints `Identity("…")`, and a `Timestamp`, a `TimeDuration` and a `Uuid` print their fields, while their `Display` prints what people read.
- **A `MigrationContext`,** which the migrations spec of #208 lets `dsl(ctx)` take, has no files: only `ReducerContext::files()` builds a `Files`, whose one field is a private `&ReducerContext`.

### The Spike

A throwaway worktree added a group with file columns to the test module, a minimal `GetFiles`, a `FileRef` wrapper without `Default`, and an environment switch:

- **Compiled and worked as they are:** plain `FileId` and `FileRef` columns, a `#[unique]` and a btree-indexed `FileRef`, and a `FileId` primary key with `#[create_wrapper]`.
- **Worked once its wrapper had no `Default`:** a `FileRef` primary key, with a foreign key to it whose `on_delete = Delete` cascaded.
- **Worked through `GetFiles`:** a `before(insert)` hook that called `dsl.ctx().files().reference(...)` on the server.
- **The switch:** an `Option` of an enum that maps `"true"` and `"false"`. The native harness set `"false"`, and the group skipped its file calls. Unset on the server, it ran them: `create`, `reference`, `copy` and `delete`.
- **The leak:** on the server, the not-found message of a `FileRef` lookup printed its secret: ``with `{ reference : 000…deadbeef…002a }` ``.

## Goals

- `#[dsl]` tables take `FileId` and `FileRef` columns, also as primary keys, unique and index columns, and foreign keys.
- Hooks reach the module's files through `dsl.ctx().files()`.
- No message of **SpacetimeDSL** prints a read secret.
- **SpacetimeDSL**'s tests create, copy and delete files on the server, and leave those calls out natively, through a variable of the module's environment.

## Non-goals

- Keeping rows and their files in step: [#214](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/214).
- Anything for `allow_file_upload` and `allow_file_delete` beyond what every reducer gets: `dsl(ctx)` works there as anywhere.
- Files for generic read code, until code needs them.
- Uploads over HTTP in the tests: the module creates its files through `files().create`.
- Refusals of `#[auto_inc]` and `#[index(direct)]` on file columns, which **SpacetimeDB** refuses itself. My call, since neither is an attribute of **SpacetimeDSL**.

## Anti-goals

- A message, a log line or a `Display` of **SpacetimeDSL** that prints a read secret.

## Approaches

- **`GetFiles` on the contexts that write, picked by you** (round 14, `1 a`): a call that can only fail on the views doesn't compile there.
- **`GetFiles` on every context, an error on the views, as `GetRandom` does:** declined (round 14, `1 b`).
- **`ReadonlyFiles` for generic read code as well:** declined (round 14, `1 c`), since nothing generic needs it yet.
- **A runtime group that a variable of the module's environment switches, picked by you** (round 14, `2 a`, through a variable rather than a mark in `test_groups!`): `false` in the native tests, `true` otherwise. It tests the typed environment variables once more, through a need of the module's own, rather than only through the made-up cases of their spec.
- **The group checking natively that `create` fails:** declined (round 14, `2 b`), since it would test **SpacetimeDB**'s stubs.
- **A reducer of its own for the file tests:** declined (round 14, `2 c`).
- **A spike first, picked by you** (round 14, `3 a`): [done](#the-spike).
- **`GetFiles` infallible on `WriteContext`, while the migrations spec decides how a `MigrationContext` relates to it, picked by you** (round 15, `1 a`): hooks write `dsl.ctx().files()`, and the migrations spec has the facts of migrations.
- **`files()` returning a `Result`, so that a `MigrationContext` can implement it with an error:** declined (round 15, `1 b`), since every hook would handle an error that only a migration has.
- **A helper of the runtime, picked by the value's type, picked by you** (round 15, `2 a`): every spelling of `FileRef` hides its secret, and other values keep their look.
- **Every value through `Debug`:** declined (round 15, `2 b`), since a string, an `Identity`, a `Timestamp`, a `TimeDuration` and a `Uuid` would print worse.
- **The recognized spellings alone:** declined (round 15, `2 c`), since an alias would leak its secret silently.

## Design

### Declaring File Columns

```rust
#[spacetimedsl::dsl(
    plural_accessor = documents,
    method(update = true, delete = true),
    hook(before(insert))
)]
#[spacetimedb::table(accessor = document, public)]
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
    if dsl.ctx().files().metadata(create_document_request.file).is_none() {
        return err!("A document needs a file that exists!");
    }

    Ok(create_document_request)
}
```

### What Changes

- **Column kinds:** `FileId` and `FileRef` get kinds of their own in `spacetimedsl_derive-input`, recognized bare, as `spacetimedb::FileId` and `spacetimedb::FileRef`, and through `spacetimedb::files`. The kinds are internal, so the crate's API doesn't change.
- **The wrapper of a `FileRef`** has no `Default`, which `FileRef` lacks. A `FileRef` spelled otherwise, such as through an alias, keeps the `Default`, which then fails to compile.
- **`GetFiles`:** in the runtime's prelude, `fn files(&self) -> spacetimedb::files::Files<'_>`, implemented for `ReducerContext` and `TxContext`, and a supertrait of `WriteContext`, so that every hook reaches it. The views keep **SpacetimeDB**'s own `ctx.files()`.
  - A `MigrationContext` has no files, so the migrations spec, which 0.30.0 releases with this one, decides how its `dsl(ctx)` relates to `WriteContext` (round 15, `1 a`).
- **Messages:** each message of **SpacetimeDSL** prints its values through a helper of the runtime, which the compiler picks by the value's type: a `FileRef` through its `Debug`, which **SpacetimeDB** wrote to hide the secret, and every other value through its `Display`, as today. So an alias or a renamed import of `FileRef` hides its secret too (round 15, `2 a`).
  - It holds for not found, unique violations, reference integrity and `#[disallow]`.
  - Deletion results print the raw key through it as well, rather than through the wrapper, whose `Display` a hand-written wrapper decides.

### Tests

- **The runtime group,** such as `file_storage_test`, with tables that hold `FileId` and `FileRef` columns and keys: a `FileRef` primary key with a foreign key to it, a unique and an indexed `FileRef`, and a `FileId` primary key.
  - Natively, it checks what needs no file, such as the not-found message of a `FileRef`, without its secret.
  - On the server, it also creates, references, copies and deletes files, through a `before(insert)` hook that reaches `files()` as well.
- **The switch:** a variable of the module's `Env`, such as `RUN_FILE_STORAGE_TESTS`, an `Option` of an enum whose variants map `"true"` and `"false"`. The native harness sets `"false"`, and unset it means `true`. My call: so that only the native harness, which can't run file calls, sets it.
- **A snapshot fixture** of file columns and keys, which shows the `FileRef` wrapper without `Default`, and the messages that print a `FileRef` through `Debug`.
- **No compile tests,** since nothing new is refused.

### Documentation

- A section "File Storage" in the SpacetimeDB reference of `docs/DOCUMENTATION.md`:
  - the columns and keys, with `FileId` recommended for keys, since a `FileRef` orders by its secret and carries its read capability wherever the key goes;
  - `files()` in hooks, through `GetFiles`;
  - the native limit;
  - that messages print no read secret.
- `GetFiles` in the guide's list of the prelude's traits, and a link in `README.md`'s features.
- A note in `docs/MIGRATION.md` for modules: a deletion result names a row by its raw key, rather than by its wrapper. Only **SpacetimeDB**'s contexts implement `WriteContext`, so `GetFiles` needs none.

## Left to the Builder

- How a message chooses `Debug` for a `FileRef` column.
- The names of the test group, its tables, the variable and its enum.
- Whether the snapshot fixture is new or extends an existing one.
