# File storage: the record

The record of the run that builds [the spec](../specs/2026-12-21-file-storage-design.md), autonomously on `upgrade-spacetimedb-to-2.19.0`, without a push or a pull request, since one pull request follows the last spec of #208.

## Global constraints

- **Each step:** `./x.sh format`, then `./x.sh lint` and `./x.sh unit-test`.
- **Each task's last step, the full gate:** `./x.sh format`, unchanged on a second run, `./x.sh lint`, `./x.sh unit-test` and `./x.sh test`, against the local server.
- **No cargo** outside `./x.sh`.
- **Markdown:** each changed file formatted and linted with markdownlint-cli2, and its tables aligned with `./format-tables.sh`.
- **Recorded diagnostics:** `.stderr` files regenerated only through the overwrite switch that `compile-tests/tests/compile_tests.rs` names, and every diff read before it's committed.

## Tasks

### Task 1: File columns and keys

- **Produces:** in `spacetimedsl_derive-input`'s internals, the column kinds `FileId` and `FileRef`, recognized bare, as `spacetimedb::FileId` and `spacetimedb::FileRef`, and through `spacetimedb::files`; the created wrapper of a `FileRef` without `Default`.
- **Produces for Tasks 2 and 3:** the runtime group `file_storage_test` of the test module, with tables that hold a `FileRef` primary key with a foreign key to it, a `#[unique]` and an indexed `FileRef`, and a `FileId` primary key, whose rows hold made-up `FileRef`s, natively and on the server.
- **Tests:** a snapshot fixture of file columns and keys; the runtime group.
- **Documentation:** the section "File Storage" in the SpacetimeDB reference of `docs/DOCUMENTATION.md`, with the columns and keys, and a link in `README.md`'s features.

### Task 2: Messages without a read secret

- **Consumes:** Task 1's runtime group and its tables.
- **Produces:** a hidden helper of the runtime, which the compiler picks by the value's type: a `FileRef` through its `Debug`, every other value through its `Display`. Every message that the generator writes prints its values through it: not found, unique violations, reference integrity, `#[disallow]` and deletion results, which print the raw key rather than its wrapper.
- **Tests:** the runtime group's messages of `FileRef` keys, without their secrets, natively; the snapshots of every message.
- **Documentation:** the section's word on messages.

### Task 3: Hooks reach the files

- **Consumes:** Task 1's runtime group and its tables.
- **Produces:** `GetFiles` in the runtime's prelude, `fn files(&self) -> spacetimedb::files::Files<'_>`, on `ReducerContext` and `TxContext`, a supertrait of `WriteContext`; the variable `RUN_FILE_STORAGE_TESTS` of the test module's `Env`, an `Option` of an enum deriving `EnvironmentValue` that maps `"true"` and `"false"`, which the native harness sets to `"false"`; a `before(insert)` hook of the group that reaches `dsl.ctx().files()`, and file calls of the group on the server.
- **Tests:** the runtime group on the server, which creates, references, copies and deletes files; natively, it leaves those calls out.
- **Documentation:** `GetFiles` in the guide's list of the prelude's traits, and the section's word on hooks and on the native limit.

## Decisions

The user's:

- Round 14: `GetFiles` on the contexts that write (`1 a`); the file tests switched by a variable of the module's environment, `false` natively and `true` otherwise, which tests the typed environment variables once more (`2 a`); a spike first (`3 a`).
- Round 15: `GetFiles` infallible, and the migrations spec decides `MigrationContext` (`1 a`); a helper picked by type (`2 a`); the design (`3 a`); the run autonomous on this branch (`4 a`); no new line in the rules (`5 b`).

Mine:

- The spellings that the kinds recognize, and a `FileRef` wrapper without `Default`.
- **SpacetimeDB**'s `Debug` of a `FileRef` as the redaction, rather than a form of ours.
- The switch is an `Option`, which unset means `true`, so that only the native harness sets it.
- No refusals of `#[auto_inc]` or `#[index(direct)]` on file columns, which **SpacetimeDB** refuses itself.
- A migration note for modules, since a deletion result names a row by its raw key, which code that compares it must follow; the design's "no note" didn't foresee that change.

## Review focus

1. A `FileRef` column spelled through an alias or a renamed import: its not-found and unique-violation messages hide the secret.
2. A foreign key to a `FileRef` primary key, written with a `FileRef` that no row holds: the reference integrity error hides the secret.
3. A deletion result of a `FileRef` key, also through a hand-written wrapper of `#[use_wrapper]`: it hides the secret.
4. A unique multi-column index over a `FileRef` column: **SpacetimeDSL**'s own uniqueness message hides the secret.
5. A hook that a procedure's `with_tx` reaches through its `TxContext` calls `dsl.ctx().files()`, and works on the server.
