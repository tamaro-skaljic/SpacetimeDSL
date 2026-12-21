# Typed environment variables: the record

The record of the run that builds [the spec](../specs/2026-12-21-typed-environment-variables-design.md), autonomously on `upgrade-spacetimedb-to-2.19.0`, without a push or a pull request, since one pull request follows the last spec of #208.

## Global constraints

- **Each step:** `./x.sh format`, then `./x.sh lint` and `./x.sh unit-test`.
- **Each task's last step, the full gate:** `./x.sh format`, unchanged on a second run, `./x.sh lint`, `./x.sh unit-test` and `./x.sh test`, against the local server.
- **No cargo** outside `./x.sh`.
- **Markdown:** each changed file formatted and linted with markdownlint-cli2, and its tables aligned with `./format-tables.sh`.

## Tasks

### Task 1: Hooks read their context's environment

- **Produces:** `spacetimedsl::GetEnvironment`, with `fn env(&self) -> spacetimedb::Environment`, in `src/get_environment.rs`, a supertrait of `Context` and in the prelude.
- **Produces for Task 2:** the group `environment_test` in `examples/test`, whose module declares `Env` through `#[spacetimedb::env]` with the optional `DEPLOYMENT_REGION`, and whose table's `before(insert)` hook stores `dsl.ctx().env().DEPLOYMENT_REGION()`; the value that the native harness sets through `set_env` in `a_fresh_test_context`, a constant of the group; the group's expected value, that constant natively and `None` on the server.
- **Tests:** the group's hook natively and on the server; a native test whose hook runs in a procedure's transaction.
- **Documentation:** the section "Typed Environment Variables" in the SpacetimeDB reference of `docs/DOCUMENTATION.md`, `GetEnvironment` in its list of the prelude's traits, the environment in its module unit testing guide's "What differs from a server", and a link in `README.md`'s features.

### Task 2: The view contexts of a reducer read its environment

- **Consumes:** Task 1's `GetEnvironment`, the group, and its expected value.
- **Produces:** the helper that `read_only_database_of` becomes, which gives the caller's database and environment to the three conversions: `as_view_context()` and `as_anonymous_view_context()` of `ReducerContext` and `TxContext`, and `as_anonymous_view_context()` of `ViewContext`.
- **Tests:** the group's steps that read the environment through each conversion, which fail natively before the fix.
- **Documentation:** the section's sentence on the view contexts, and the helper's doc, which keeps the link to SpacetimeDB#6908.

## Decisions

The user's, in round 11:

- The design as written (`1 a`).
- The run autonomous on this branch (`2 a`).

Mine:

- The variable's name, `DEPLOYMENT_REGION`, and its native value, a constant of the group, which the harness sets for every group's database, as a publish sets the module's environment for the whole database.
- `Env` declared in the group's file, since no other group reads the environment.
- The group's expectations by target, through `cfg!(target_arch = "wasm32")`, since only the native harness supplies a value.
- A link in `README.md`'s features, as the other features of the SpacetimeDB reference have.

## Review focus

1. A hook in a procedure's transaction, on the `TxContext` of `try_with_tx`, reads the procedure's environment, natively too.
2. A hook that is generic over `T: WriteContext` calls `dsl.ctx().env()` with the prelude imported, and the accessors of `Env` with its `EnvAccess` imported where `Env` lives in another module.
3. An optional variable without a value reads `None` on the server, where the group passes.
4. The anonymous view context of a reducer's view context reads the reducer's environment.
5. The diagnostics of rejected tables don't change through the new supertrait of `Context`, so the compile tests stay green.
