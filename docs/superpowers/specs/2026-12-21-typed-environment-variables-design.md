# Typed environment variables

A small spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208), after [module unit testing](2026-12-19-module-unit-testing-design.md), for [#212](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/212). **SpacetimeDSL** 0.30.0 releases it with the other specs of #208.

## Why

- **SpacetimeDB** 2.19.0 brought typed environment variables, from its pull request [#5887](https://github.com/clockworklabs/SpacetimeDB/pull/5887): `#[spacetimedb::env] pub struct Env { ... }` declares a module's variables, and the trait `EnvAccess`, which the macro generates on `spacetimedb::Environment`, reads each of them, such as `ctx.env.API_KEY()`.
- Each context that **SpacetimeDSL** supports has `pub env: spacetimedb::Environment`, a `Copy` handle: `ReducerContext`, `ViewContext` and `AnonymousViewContext`, and `TxContext` through `Deref`. **SpacetimeDB** has no `Ctx*` trait for it, so a hook, which is generic over its context and gets `dsl: &DSL<'_, T>`, can't reach it.
- **SpacetimeDB**'s conversions to view contexts give them `Environment::default()` rather than the caller's `env`, whose reads fail natively, as [SpacetimeDB#6908](https://github.com/clockworklabs/SpacetimeDB/issues/6908) names. **SpacetimeDSL**'s conversions carry the caller's database since the module unit testing spec, and left the `env` to this one.

## Goals

- Hooks, and any code that is generic over `Context`, read their context's environment.
- The view contexts that **SpacetimeDSL**'s conversions build read their caller's environment, natively too.

## Non-goals

- Generated code: `#[dsl]` never meets the struct of `#[spacetimedb::env]`, which isn't a table, and `EnvAccess` reads any `Environment`.
- `ProcedureContext` and `HandlerContext`, which `Context` doesn't cover. A procedure reaches the environment through the `TxContext` of its `with_tx`.

## Anti-goals

- A second way to the environment beside `dsl.ctx()`.

## Approaches

- **A trait of SpacetimeDSL's own, beside `GetAuth` and `GetTimestamp`, picked by you** (round 11, `1 a`): hooks reach the environment through `dsl.ctx()`, as they reach every other capability.
- **A method on `DSL`, `dsl.env()`:** declined, since it would be a second way in.
- **A trait of SpacetimeDB's:** none exists. [#216](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/216) records moving the runtime's traits onto **SpacetimeDB**'s.

## Design

- **`spacetimedsl::GetEnvironment`:** `fn env(&self) -> spacetimedb::Environment`, for `ReducerContext`, `TxContext`, `ViewContext` and `AnonymousViewContext`, and a supertrait of `Context`. A hook reads `dsl.ctx().env().API_KEY()`, with the module's `EnvAccess` in scope.
  - My call: it gives the handle rather than a `Result`, unlike the sender or the timestamp, since every context has one.
- **The conversions:** `as_view_context()` and `as_anonymous_view_context()` of `ReducerContext` and `TxContext`, and `as_anonymous_view_context()` of `ViewContext`, copy the caller's `env` beside its database, through the helper that `read_only_database_of` becomes. Its doc keeps the link to SpacetimeDB#6908, since it goes once a **SpacetimeDB** release carries the fix.
- **Documentation:** a section "Typed Environment Variables" in the SpacetimeDB reference of `docs/DOCUMENTATION.md`, with a hook that reads a variable, which links **SpacetimeDB**'s documentation of `#[spacetimedb::env]`.
- **`docs/MIGRATION.md`:** no note, since no module has to change: only **SpacetimeDB**'s context types implement `Context`, all of them in **SpacetimeDSL**.

## Tests

- `examples/test` declares an optional variable through `#[spacetimedb::env]`, which the native harness sets through `TestContext::set_env`.
  - My call: optional, so the server needs no value. Neither a `spacetime.json` nor `./x.sh test` changes, and the value stands once, in the harness.
- A runtime group reads the variable in a hook, through `dsl.ctx().env()`, and in views called from a reducer, through each conversion, and compares the reads.
  - Natively, all of them read the value, and the views' reads fail before the fix. On the server, all of them read `None`.

## Left to the builder

- The helper's new name, and the group's file, variable and hook.
- Whether `README.md` links the new section, as it links the other features of the SpacetimeDB reference.
