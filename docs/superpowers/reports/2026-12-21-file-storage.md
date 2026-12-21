# File storage: report

**Table of Contents:**

- [Skipped changes](#skipped-changes)
- [What was built](#what-was-built)
  - [Facts found](#facts-found)
- [Checks](#checks)
- [Review](#review)
- [Rulings I made](#rulings-i-made)
- [Next](#next)

**Answer Template:** None, because there are no questions in this file.

## Skipped changes

None.

## What was built

Commits `1212a87..d9d6b2a` on `upgrade-spacetimedb-to-2.19.0`, as [the design](../specs/2026-12-21-file-storage-design.md) and [the record](../plans/2026-12-21-file-storage.md) say:

- **File columns and keys:** `FileId` and `FileRef` columns, also as primary keys, unique and index columns, and foreign keys. The wrapper of a `FileRef` has no `Default`, which a `FileRef` lacks, and a foreign key to a `FileRef` key checks every value.
- **No message prints a read secret:** every message of **SpacetimeDSL** writes its values through `written_message_value!`, which the compiler picks by the value's type: a `FileRef`, or a reference to one at any depth, through its `Debug`, and every other value through its `Display`, as before.
  - Deletion results name a row by its raw key rather than by its wrapper, and their CSV quotes a value with a comma.
  - An alias or a renamed import of `FileRef` hides its secret too.
- **Hooks reach the files:** `GetFiles` gives the contexts that write `files()`, as a supertrait of `WriteContext`, so `dsl.ctx().files()` works in every hook.
- **The tests:**
  - The runtime group `file_storage_test` holds made-up `FileRef`s in keys and lookups, natively and on the server.
  - It checks ten messages for the secret: gets and deletes by a primary key, a unique column and an alias, a dangling foreign key, unique violations, also through the alias, a multi-column uniqueness, and a deletion through a hand-written wrapper with its CSV.
  - On the server, a hook asks the files whether a file exists, and the group creates, copies and deletes files. `RUN_FILE_STORAGE_TESTS` of the test module's environment leaves that out natively.
  - A snapshot fixture pins the file columns.
- **The documentation:** the section "File Storage" in the guide's SpacetimeDB reference, `GetFiles` in its prelude list, the wrapper reference, a link in `README.md`, and a note in `docs/MIGRATION.md` on deletion results.

### Facts found

- **The spike:** plain file columns, a unique or indexed `FileRef` and a `FileId` primary key worked already, while a `FileRef` primary key failed on its wrapper's `Default`, and the not-found message of a `FileRef` lookup printed its secret.
- **A worktree that shares the build cache** of the checkout leaves artifacts that look fresh to the checkout, built from the worktree's sources. Touching the sources rebuilt them, and a worktree gets a cache of its own from now on.

## Checks

The full gate on the run's last commit: `./x.sh format` left the tree unchanged, `./x.sh lint` passed, `./x.sh unit-test` gave 72 tests in `derive`, the compile tests and 48 native tests, and `./x.sh test` and `.\x.ps1 test` logged "Test executed successfully!". With a check of the file calls broken, the server run failed, so the server runs them.

## Review

Four fresh reviewers on Opus at max effort reviewed `1212a87..11328c8`, 7,290 changed lines, most of them generated snapshots, and left no file unread:

- **Part 1,** the code, the compile test, the test module, the docs and two tables of the new fixture: every file in full, the docs in the sections that the range touches.
- **Parts 2 to 4,** the snapshots: the new ones in full, and the uniform rewrites of the existing ones through the diff against a tally, a few of them in full.

All four found the same critical leak: a delete by a unique `FileRef` column without a wrapper passed `&&FileRef` to the helper, whose bound covered one reference only, so its not-found message printed the secret. Fixed in `d9d6b2a`: the helper sees through any depth of reference, the generator's extra `&` is gone, and the group checks the deletes by a missing download, which failed before.

Also fixed there:

- The cascades' invariant panics write their keys through the helper, and `#[disallow]` no longer writes a row key twice.
- The CSV of a deletion result quotes a value with a comma, which the row value of a `FileRef` key has.
- The docs name `FileRef` among the wrappers without `Default`, say correctly which columns need a wrapper, warn that a `FileRef` in a public table gives every subscriber its read capability, say how `#[create_wrapper]` knows a `FileRef`, and link docs.rs.
- The alias's unique violation and the spelling `spacetimedb::FileRef` got tests.

## Rulings I made

- `FileId` keeps the kind of every other type, rather than one of its own, as the design said, since nothing that the DSL generates treats it apart.
  - Two foreign keys to one table that spell it `FileId` and `spacetimedb::FileId` are refused as disagreeing, as two spellings of `Identity` are.
- Deletion results name a row by its raw key, so that a hand-written wrapper can't print a secret into them, with a migration note that the design didn't foresee.
  - Code that compares a `row_value` with a wrapper's `Display` changes, as the note says.
- A hook in a procedure's transaction has no server test of its own, since the server run calls reducers only. The `GetFiles` of a `TxContext` calls the same `ReducerContext::files`, which the server's file calls cover.
  - A fault that only a procedure's transaction shows would go unnoticed.
- The compile test of an unsupported unique `Option` column now shows the helper's unmet bounds among its errors, rather than the missing `Display`.
  - A developer who declares such a column meets the helper's internals.

The other rulings are names and wordings, which the diff shows, and stand in the ledger's copy, `.tmp/issue-208-file-storage/progress.md`.

## Next

The spec on migrations, [#213](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/213), whose brainstorm starts once you've read this. It decides how a `MigrationContext`, which has no files, relates to `WriteContext`, whose supertrait `GetFiles` now is.
