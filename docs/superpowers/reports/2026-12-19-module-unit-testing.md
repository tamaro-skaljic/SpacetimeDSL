# Module unit testing: report

**Table of Contents:**

- [Skipped changes](#skipped-changes)
- [What was built](#what-was-built)
- [The drafts for SpacetimeDB](#the-drafts-for-spacetimedb)
- [Checks](#checks)
- [Review](#review)
- [Rulings I made](#rulings-i-made)
- [Left open](#left-open)
- [Next](#next)

**Answer Template:** None, because there are no questions in this file.

## Skipped changes

None.

## What was built

Commits `806cdcb..1dfc890` on `upgrade-spacetimedb-to-2.19.0`:

- **The runtime groups natively:** `examples/test` declares each group once, in `test_groups!`, which gives `TEST_GROUPS` and a native test per group, each in a database of its own through `TestContext`. `./x.sh unit-test` runs them, through `gen-x.sh`, and `AGENTS.md` says so.
- **The conversions to view contexts:** `as_view_context()` and `as_anonymous_view_context()` of reducer and transaction contexts, and the anonymous conversion of a view context, take the caller's database handle, through one helper, `read_only_database_of`, whose doc says why and when it goes.
  - Before the fix, `entity` and `paired_unique_index_test` failed natively, and a new step of `entity` covers the third conversion.
- **The ways in:** native tests run `my_procedure` through `procedure_context`, and read committed rows through the test context's view contexts. The comment at `my_procedure` says that the native tests call it.
- **The guide:** "Module Unit Testing" in `docs/DOCUMENTATION.md`'s SpacetimeDB reference, which `README.md` links.
- **Unchanged:** the generated code, and `docs/MIGRATION.md`, since nothing that a module writes changes.

## The drafts for SpacetimeDB

`.tmp/issue-208-spacetimedb-drafts.md`, sent beside this file, with the steps to file them:

- **Issue A and its pull request:** the three conversions build their view contexts on the host's database with the default environment. The diffs of a failing test and of the fix ran on 2.19.0, and apply to `master`.
- **Issue B:** outside a transaction, a test context doesn't find a table whose canonical name differs from its accessor.
- **End to end:** SpacetimeDSL's 44 native tests pass without its own fix on the patched 2.19.0.

## Checks

The full gate on `1dfc890`:

- `./x.sh format`: unchanged on a second run.
- `./x.sh lint`: clean.
- `./x.sh unit-test`: 69/69 snapshot tests, the compile tests, and 44/44 native tests.
- `./x.sh test`: "Test executed successfully".

## Review

A self-review of the range's 482 changed lines read every file in full, and found one thing, fixed in `1dfc890`: the guide's limit of canonical names named a table of SpacetimeDSL's own test module. A reproduction showed that a table with a `name = "..."` of its own fails the same way, which the guide and issue B now say.

## Rulings I made

- `Cargo.lock` left out of the range's count, so that the review was a self-review rather than one by fresh reviewers: its 2,905 lines are cargo's resolution of `test-utils`' dependencies.
  - No fresh reviewer read the range's 482 lines.
- The upstream test and fix ran in the published 2.19.0 package rather than in SpacetimeDB's workspace, whose toolchain, 1.98.1, isn't installed. Both files equal `master`'s, and both diffs apply to it.
  - The pull request's CI is the first run in SpacetimeDB's workspace.

The other rulings are names and wordings, which the diff shows, and stand in the ledger's copy, `.tmp/issue-208-module-unit-testing/progress.md`.

## Left open

- **Links to issues A and B:** once you've filed them, give me their numbers. The doc of `read_only_database_of` then links A, and the guide's limit links B.
- **The view contexts' environment:** in the spec on typed environment variables, as you decided.

## Next

The spec on typed environment variables, #212, whose brainstorm starts once you've read this.
