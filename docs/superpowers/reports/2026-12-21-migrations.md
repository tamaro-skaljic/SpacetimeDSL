# Migrations: report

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

Commits `1c0cc69..8172442` on `upgrade-spacetimedb-to-2.19.0`, as [the design](../specs/2026-12-21-migrations-design.md) and [the record](../plans/2026-12-21-migrations.md) say. The guide only:

- **A section "Migrations"** in the guide's **SpacetimeDB** reference:
  - **SpacetimeDSL** takes no part in a migration, which goes through **SpacetimeDB**'s own API, and the section links **SpacetimeDB**'s page on manual migrations.
  - The table's own module builds its rows, through a constructor that the migration calls, since the migration's module can't set the columns that **SpacetimeDSL** requires private. A table in the crate root needs none.
- **`README.md`** links the section beside the other features of 2.19.0.
- **"Helper Function Signatures"** shows signatures that compile:
  - A helper that writes takes the `DSL` of any `WriteContext`.
  - One that only reads takes the `ReadOnlyDSL` of any `ReadContext`, which a reducer builds through `ReadOnlyDSL::from(&dsl)` and a view through `read_only_dsl(ctx)`.
- **The handoff of #208** records the floor of migrations, and this spec as done.

### Facts found

- **The check before the design,** on the local server:
  - A module with `#[dsl]` tables migrates through **SpacetimeDB**'s API, and `spacetime migrate generate` works on it.
  - The rows keep their ids and timestamps.
  - The DSL works on them afterwards: creates continue the sequence, deletes cascade, and updates refresh `modified_at`.
- **The build cache after the container's restart:**
  - The host binaries in `target` from before it linked the loader of a Nix glibc, `/nix/store/r3hvhzl5…-glibc-2.44-57`, which is gone. So each build script failed to start with "No such file or directory".
  - The C compiler is now the system's `/usr/bin/gcc`, whose binaries link `/lib64/ld-linux-x86-64.so.2`, which a Nix update can't remove. So it was a one-time transition.

## Checks

- **The full gate on Task 1's commit:**
  - `./x.sh format` left the tree unchanged, and `./x.sh lint` passed.
  - `./x.sh unit-test` gave 72 tests in `derive`, the compile tests and 48 native tests.
  - `./x.sh test` logged "Test executed successfully!".
- **The review's fix,** one paragraph of the guide: markdownlint and `./x.sh format` passed on it, the checks that it touches.

## Review

A self-review, since the range changed 104 lines. It found one wrong statement:

- **The finding:** the section said that a `#[dsl]` table keeps its id private.
- **What the DSL requires:** private columns only where it fills them, such as the timestamps, and everywhere in a table with `method(update = false)`.
- **Fixed** in `8172442`.

## Rulings I made

- The run deleted the 134 executables in `target` whose loader was missing, and cargo rebuilt them. It kept the 78 libraries, since the system's glibc is 2.44 too.
  - A library that fails to load would need a rebuild as well.

The other decisions are placements and wordings, which the record names.

## Next

The release of 0.30.0, and one pull request into `main` whose title names every spec of #208.
