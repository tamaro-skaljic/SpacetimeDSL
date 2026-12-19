# Record: module unit testing

Spec: [`docs/superpowers/specs/2026-12-19-module-unit-testing-design.md`](../specs/2026-12-19-module-unit-testing-design.md).

## Run

- Autonomous, on the branch `upgrade-spacetimedb-to-2.19.0`: each green step is committed without a stop, and the whole range gets reviewed at the end.
- A short report follows the run.
- No push and no pull request: one pull request follows the last spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208).
- The local **SpacetimeDB** 2.19.0 server keeps running for the runtime gate.

## Global constraints

- **A step's checks:** `./x.sh format`, then `./x.sh unit-test`, which runs the native runtime groups from Task 1 on, and `./x.sh test` where the step changes the runtime crate or `examples/test`.
- **The task's full gate:** `./x.sh format` changing nothing on a second run, `./x.sh lint`, `./x.sh unit-test` and `./x.sh test`.
- **Recorded output:** no snapshot changes, since the generator doesn't change.

## Tasks

### Task 1: The runtime groups natively, and the conversions to view contexts fixed

- `examples/test` gains its dev-dependency on `spacetimedb` with `test-utils`.
- One list of groups in `examples/test/src/lib.rs` gives both `TEST_GROUPS` and one native test per group, through a macro.
- `examples/test/src/native_tests.rs` produces `run_in_a_database_of_its_own(group_name, run_tests)`, which runs a group through `TestContext::with_reducer_tx(TestAuth::internal(), ...)` and fails with the group's name and message.
- `gen-x.sh`'s `unit-test` runs `cargo test -p spacetimedsl_test`, and `x.sh` and `x.ps1` are generated again.
- **Red:** natively, `entity` and `paired_unique_index_test` fail by the spec's cause. Any other failing group gets investigated.
- **The fix:** the `*_ok` macros of `src/as_view_context.rs` and `src/as_anonymous_view_context.rs` give the view context the caller's database handle. Green natively and on the server.
- **The third conversion:** a step of `entity` calls `my_anonymous_view` through `dsl.ctx().as_view_context()?.as_anonymous_view_context()?`, which fails natively until the `AsAnonymousViewContext` of `ViewContext` gives the anonymous view context the view context's own database handle.
- **Documentation:** `AGENTS.md`'s gates and runtime gate, and the doc comment of `TEST_GROUPS`.

### Task 2: The procedure and view ways in, tested and shown in the guide

- `examples/test/src/native_tests.rs` gains native tests that run `component::hook_test::my_procedure` through `test_context.procedure_context(TestAuth::internal())`, and `my_view` and `my_anonymous_view` through `test_context.view_context(..)`, `test_context.anonymous_view_context()` and the anonymous conversion of a view context.
- They guard what Task 1 made work, so they pass from their start, which the task's ledger line says.
- The `FIXME` at `my_procedure` says that the server run can't call a procedure, while the native tests do.
- **Documentation:** the section "Module Unit Testing" in `docs/DOCUMENTATION.md`'s **SpacetimeDB** Server-Side Reference, whose examples follow these tests, and its link in `README.md`'s feature list.

### Task 3: The drafts for SpacetimeDB

- Outside the repository, with no commit in it.
- An issue and a pull request: the three conversions to view contexts build them from the host's database and the default environment, rather than from the caller's. The pull request's change comes as patches on **SpacetimeDB**'s `master`: first a test that fails without the fix, then the fix.
- An issue: outside a transaction, a test context finds a table by its canonical name only, with the reproduction that the spec describes.

## Decisions

- **The user's:** the conversions fixed in the runtime crate now, with drafts for **SpacetimeDB**; the runtime groups natively beside the server run, in `./x.sh unit-test`; the guide naming the limit of canonical names, with a draft; `env` left to the spec on typed environment variables, while the drafts name it; the run autonomous on this branch.
- **Mine:** the third conversion fixed too, and native tests of the procedure and view ways in, both written into the spec.

## Review focus

- A runtime group that returns an `Err` natively: its test fails, naming the group and its message.
- Rows that one native test writes: no other native test sees them, since each runs in a database of its own.
- A view called from a reducer on a server: it reads what it read before the fix, which the server run shows.
- A view context that `TestContext` hands out, converted to an anonymous one: it reads the test datastore.
- A procedure run natively through `procedure_context`: its transaction commits what `dsl(ctx)` wrote.
