# Migrations: the record

The record of the run that builds [the spec](../specs/2026-12-21-migrations-design.md), autonomously on `upgrade-spacetimedb-to-2.19.0`, without a push or a pull request, since one pull request follows the last spec of #208.

## Global constraints

- **Each step:** `markdownlint-cli2 --fix` on each Markdown file that it changes, then `./x.sh format`.
- **The task's last step, the full gate:** `./x.sh format`, unchanged on a second run, `./x.sh lint`, `./x.sh unit-test` and `./x.sh test`, against the local server.

## Seams

None that a test sits at, since the spec changes the guide only. Its examples got compiled before they go into the guide, in a throwaway module: the migration on the local server, which published, seeded, migrated and checked the rows, and the helper signatures through `spacetime build`. (Mine.)

## Tasks

### Task 1: The guide on migrations

- **A section "Migrations"** in the guide's **SpacetimeDB** reference: **SpacetimeDSL** takes no part, the link to **SpacetimeDB**'s page, and the constructor in the table's own module, with the design's example.
- **`README.md`** links it beside the other features of 2.19.0.
- **"Helper Function Signatures":** a helper that writes takes a `DSL<'_, T>` with `T: WriteContext`, and one that only reads a `ReadOnlyDSL<'_, T>` with `T: ReadContext`, which a reducer passes through `ReadOnlyDSL::from(&dsl)` and a view through `read_only_dsl(ctx)`.
- **The handoff of #208** records the floor of migrations as the spec settles it.
- It produces nothing for a later task.

## Decisions

- **Round 16, the maintainer's answer:** **SpacetimeDSL** stays out of a migration's way, and the guide says so, linking **SpacetimeDB**'s docs.
- **Round 17:** the short design approved (`1 a`); this autonomous run (`2 a`); #215 closed as not planned by the maintainer (`3 a`); no new preference line (`4 c`).
- **Mine:** the section stands after "File Storage" and before "Module Unit Testing", and the line of `README.md` after the one of file storage.
- **Mine:** the section says that a table in the crate root needs no constructor, since every module of the crate sees its private fields.

## Review focus

1. A reader whose `#[dsl]` table sits in a module of its own copies the example: it compiles, since the constructor stands in the table's module.
2. A reader whose table sits in the crate root writes no constructor that the guide makes them think they need.
3. A reader who writes `dsl(ctx)` in a migration learns from the guide, before the compiler, that it doesn't take a `MigrationContext`.
4. The corrected helper signatures compile for a reducer and a view, as their example calls them.
5. The link to **SpacetimeDB**'s page on manual migrations resolves.
