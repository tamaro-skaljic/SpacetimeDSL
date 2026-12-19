# Module unit testing

A spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208), after [getters and setters](2026-12-19-getters-and-setters-design.md), for [#209](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/209). **SpacetimeDSL** 0.30.0 releases it with the other specs of #208.

## Why

- **SpacetimeDB** 2.17.0 brought module unit testing, from its pull request [#5558](https://github.com/clockworklabs/SpacetimeDB/pull/5558), and 2.19.0 forks of a seeded test database, from [#6723](https://github.com/clockworklabs/SpacetimeDB/pull/6723). `spacetimedb::test_utils::TestContext`, behind the feature `test-utils`, runs a module natively with `cargo test`, without a server.
- Module developers who model with `#[dsl]` tables want to test their modules that way. #208 gives the feature its floor: `dsl(ctx)` works in `TestContext`, and a guide says how.
- A throwaway spike ran **SpacetimeDSL**'s runtime groups natively, each in a fresh `TestContext`. Every group passed, except the last step of `entity`, which calls views from a reducer.

## Goals

- `dsl(ctx)` and `read_only_dsl(&ctx)` work on every context that `TestContext` hands out, and every conversion to a view context, through `as_view_context()` or `as_anonymous_view_context()`, reads the test datastore.
- A guide tells module developers how to test a `#[dsl]` module natively, and names the limits.
- **SpacetimeDSL**'s own runtime groups run natively in `./x.sh unit-test`, each in a database of its own, beside the server run of `./x.sh test`.

## Non-goals

- A test runtime or test helpers of **SpacetimeDSL**'s own: `TestContext` is adopted, not built.
- A change to what the generator emits.
- A workaround in **SpacetimeDSL** for the gap of [canonical names outside a transaction](#canonical-names-outside-a-transaction): it is **SpacetimeDB**'s to fix.
- The runtime's per-context traits built on **SpacetimeDB**'s `Ctx*` traits: [#216](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/216).

## Anti-goals

- A change on a server: the runtime fix leaves a published module as it is, which the server run shows.
- A list of the runtime groups beside `TEST_GROUPS`, which could miss a group.
- Native runs in place of the server run, since they differ from a server, as [What `TestContext` hands out](#what-testcontext-hands-out) says.

## Facts found

### What `TestContext` hands out

In **SpacetimeDB** 2.19.0's `src/test_utils.rs`:

| `TestContext`'s function                            | Hands out                                                                                                                   | The DSL wraps it with           |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------- |
| `with_reducer_tx(auth, body)`                       | a `&ReducerContext`, in a transaction that commits on `Ok` and rolls back on `Err` or a panic                               | `dsl(ctx)`                      |
| `procedure_context(auth)`                           | a `ProcedureContext`, whose `try_with_tx` and `with_tx` hand out a `&TxContext` on the test datastore, only with `unstable` | `dsl(ctx)` inside `try_with_tx` |
| `view_context(auth)` and `anonymous_view_context()` | a `ViewContext` and an `AnonymousViewContext`, outside a transaction                                                        | `read_only_dsl(&ctx)`           |

- **Sender:** `TestAuth::internal()` makes an internal call, without a connection id or a JWT, whose sender is the test context's `identity`, `Identity::ZERO` unless the test sets it. `TestAuth::from_jwt_payload(...)` makes an authenticated call.
- **Clock:** `ctx.timestamp` comes from `test_context.clock`, which starts at the Unix epoch, and which `set` and `advance` move.
- **Random numbers:** `test_context.rng` seeds them, with 0 unless the test sets another seed.
- **`unstable`:** **SpacetimeDSL**'s runtime crate depends on `spacetimedb` with `unstable`, through the workspace's dependency, so every module that uses **SpacetimeDSL** has `procedure_context`.
- **Logging:** `log` records show nothing natively, since **SpacetimeDB** installs its logger only on a server.
- **Documentation:** **SpacetimeDB** documents `TestContext` only in its source: docs.rs builds the crate without `test-utils`, and its README doesn't mention it.

### The conversions to view contexts

- `entity`'s runtime group calls its views with `dsl.ctx().as_view_context()?` and `dsl.ctx().as_anonymous_view_context()?`. Natively, every table lookup of these view contexts fails with `table_id_from_name() call failed: Errno { code: 1, message: "ABI called by host returned an error" }`. `paired_unique_index_test` calls its view with `dsl.ctx().as_anonymous_view_context()`, so it fails natively by the same cause.
- **Cause**, in 2.19.0 and on **SpacetimeDB**'s `master` on 2026-12-19: `ReducerContext::as_read_only()` builds `ViewContext::new(self.sender)`, and `as_anonymous_read_only()` builds `AnonymousViewContext::default()`. Both read through the host, rather than through the test datastore that the reducer's own `db` reads.
- **A third conversion:** the runtime's `AsAnonymousViewContext` of `ViewContext` calls `ViewContext::as_anonymous()`, which builds `AnonymousViewContext::default()` as well. No runtime group calls it.
- **The environment:** these conversions give the view contexts `Environment::default()` as their `env`, rather than the caller's, and its reads fail natively.
- **The spike's fix,** which made `entity` pass: in the `*_ok` macros of `src/as_view_context.rs` and `src/as_anonymous_view_context.rs`, the view context takes the caller's database handle, `spacetimedb::CtxDbRead::db_read_only(self).clone()`. Both macros serve `ReducerContext` and `TxContext`.
- **Upstream:** no issue on it. **SpacetimeDB**'s [#6302](https://github.com/clockworklabs/SpacetimeDB/pull/6302), merged in October 2026, made `ProcedureContext::with_tx` use the test datastore in the same way, and carried the caller's `env` into its test transaction.

### Canonical names outside a transaction

Reproduced on 2026-12-19 with `examples/test`'s table `entity_relationship2`, whose canonical name is `entity_relationship_2`:

- Outside a transaction, `test_context.db`, `test_context.view_context(auth)` and `test_context.anonymous_view_context()` find a table by its canonical name only. `count()` on `entity_relationship2` panics with `table_id_from_name() call failed: Errno { code: 4, message: "No such table" }`, and so does the read-only DSL's `count_of_all_entity_relationships2()`, which calls it.
- Index lookups work there: a filter by the index of `child_entity_id`, and the read-only DSL's `get_entity_relationship2_by_id`, which gave a `NotFoundError`.
- Inside `with_reducer_tx`, `count()` works, and so does every operation on a table whose canonical name equals its accessor, such as `entity_relationship`.
- **Upstream:** no issue on it.

### Running the groups natively

From the spike:

- The tests stand in `examples/test/src` under `#[cfg(test)]`, since the crate builds only as a `cdylib` and `TEST_GROUPS` is private.
- A dev-dependency on `spacetimedb` with `test-utils` is all that they need to build and link. The module's `wasm32` build gets no test datastore.
- `test-utils` brings in **SpacetimeDB**'s engine and datastore: 275 crates against about 100, a cold build of the test binary of 1 min 13 s on 16 cores, and a binary of about 100 MB. The groups run in 1.43 s.
- `./x.sh lint`'s clippy, with `--all-targets`, and its `cargo fmt --check` pass with them.
- Each group runs in a transaction of its own, with the sender, clock and random seed of [What `TestContext` hands out](#what-testcontext-hands-out), and no group depends on these.
- `paired_unique_index_test`, `cache_policy_and_canonical_names_test` and `unique_hash_multi_column_index_test` came after the spike, so they haven't run natively yet.

## Approaches

- **A view called from a reducer: fixed in SpacetimeDSL's runtime crate now, with an issue for SpacetimeDB and the fix as its pull request, both drafted as files, picked by you.** **SpacetimeDSL**'s fix goes once a **SpacetimeDB** release has it. A view called from a reducer is part of what `dsl(ctx)` offers, and a fork of **SpacetimeDB** can't carry the fix, since a crate on crates.io depends only on published crates.
  - Declined: the fix in **SpacetimeDSL** only, and the fix left to **SpacetimeDB**, with the guide naming the limit.
- **SpacetimeDSL's runtime groups natively, beside the server run, in `./x.sh unit-test`, picked by you:** they prove the floor for everything that the DSL generates, each group in a database of its own.
  - Declined: native runs in place of the server run, and no native runs, with one native test as the guide's example.
- **Canonical names: the guide names the limit, and an issue for SpacetimeDB is drafted as a file, picked by you,** once the reproduction above confirmed the gap.
  - Declined: the guide alone.
- **The view contexts' environment: carried by the spec on typed environment variables, while the drafts for SpacetimeDB name it with the database handle, picked by you.** The environment variables and their tests belong to that spec, the next one, and no release comes between the two.
  - Declined: carried in this spec, with `examples/test`'s first environment variable, and the database handle alone, here and in the drafts.

## Design

### The runtime fix

- The `*_ok` macros of `as_view_context()` and `as_anonymous_view_context()` give the view context that **SpacetimeDB** builds the caller's database handle, as the spike did.
- **The third conversion, my call:** the `AsAnonymousViewContext` of `ViewContext` gives the anonymous view context the view context's own database handle, since it has the same cause, and a view context that `TestContext` hands out couldn't convert without it.
- **The environment:** the view contexts keep **SpacetimeDB**'s default `env` in this spec. The spec on typed environment variables gives them the caller's, with its tests, once `examples/test` declares its first environment variable.
- On a server, a reducer's database is the host's already, so nothing changes there. Natively, the view context reads the test datastore.
- A comment beside each assignment says why it is there, and that it goes once a **SpacetimeDB** release builds the view contexts from the caller's database. It links **SpacetimeDB**'s issue once that is filed.
- No note in `docs/MIGRATION.md`, since nothing that a module writes changes.

### The runtime groups natively

- `examples/test/Cargo.toml` gains `[dev-dependencies] spacetimedb = { workspace = true, features = ["test-utils"] }`.
- One `#[test]` per group runs the group in a `TestContext` of its own, through `with_reducer_tx(TestAuth::internal(), |ctx| group(&dsl(ctx)))`, and fails with the group's name and error message.
- One declaration of a group gives it both its place in `TEST_GROUPS` and its native test, such as a macro over the list, so that a new group can't miss its test, and no test compares two lists.
- The groups' assertions stay relative where they count rows, since the server run still shares one database between them.
- **A step of `entity`, my call,** calls a view through the anonymous conversion of a view context, such as `dsl.ctx().as_view_context()?.as_anonymous_view_context()?`, natively and on the server.
- **The procedure and view ways in, my call:** beside the groups, native tests run `component::hook_test::my_procedure` through `test_context.procedure_context(TestAuth::internal())`, and views of the runtime groups, such as `my_view` and `my_anonymous_view`, through `test_context.view_context(..)`, `test_context.anonymous_view_context()` and the anonymous conversion of a view context. The guide's examples follow these tests. The `FIXME` at `my_procedure` then says that the server run can't call a procedure, while the native tests do.
- `gen-x.sh`'s `unit-test` gains `cargo test -p spacetimedsl_test`, and `x.sh` and `x.ps1` are generated again. CI runs `./x.sh unit-test` already.
- `AGENTS.md`:
  - **The gates:** `unit-test` runs the native runtime groups too.
  - **"Never invoke `cargo` directly":** its reason, a member that fails to link on its own, no longer holds, since `spacetimedb-bindings-sys` ships native stubs. `./x.sh` stays the only entry point.
  - **The runtime gate:** it runs natively and on the server. Only the server run is the real **SpacetimeDB**, and there the groups share one database.

### The guide

- A section "Module Unit Testing" in `docs/DOCUMENTATION.md`'s **SpacetimeDB** Server-Side Reference, beside "Procedures" and "Views", with a link from `README.md`'s feature list.
- What it shows:
  - The dev-dependency on `spacetimedb` with `test-utils`.
  - The three ways in of [What `TestContext` hands out](#what-testcontext-hands-out), each with a short example: a reducer's logic, a procedure's, which needs `unstable`, as **SpacetimeDSL**'s dependency enables already, and a view's, through `read_only_dsl` or the view function itself.
  - What differs from a server: the sender without a connection id, the clock, which fills the `created_at` and `modified_at` columns, the random seed, and logging.
  - The limit of canonical names outside a transaction, what works instead, and **SpacetimeDB**'s issue once it is filed.
  - For the rest of `TestContext`, such as `fork()` and `template()`, a link to **SpacetimeDB**'s `test_utils.rs` at the tag `v2.19.0`.

### The drafts for SpacetimeDB

Written outside the repository, for you to file:

- **An issue and a pull request:** `ReducerContext::as_read_only()`, `ReducerContext::as_anonymous_read_only()` and `ViewContext::as_anonymous()` build their view contexts from the host's database and the default environment, rather than from the caller's, so in a native test they read through the host. The pull request builds them from the caller's database handle and environment, as #6302 did for `ProcedureContext::with_tx`. Its change comes as patches on **SpacetimeDB**'s `master`: first a test that fails without the fix, then the fix.
- **An issue:** outside a transaction, a test context finds a table by its canonical name only, with the reproduction above.

## Tests

- Every runtime group passes natively, each in a database of its own. `entity` and `paired_unique_index_test` fail natively before the runtime fix, and pass after it. `entity`'s step through the anonymous conversion of a view context fails natively until that conversion is fixed too.
- The native tests of the procedure and view ways in pass.
- The server run passes unchanged.
- A new group gets its native test from its one declaration.
- The full gate: `./x.sh format` unchanged on a second run, `./x.sh lint`, which lints the native tests, `./x.sh unit-test`, now with the native groups, and `./x.sh test`.

## Left to the builder

- The shape of the declaration that gives a group its native test.
- Where the native tests' code stands within `examples/test/src`.
- Which views the native tests of the view ways in call, and the rows that they create first.
- The guide's wording and examples.
- The wording of the runtime fix's comments, and of the drafts.
