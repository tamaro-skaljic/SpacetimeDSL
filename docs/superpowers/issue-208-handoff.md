# Issue 208: Where the Work Stands

Where [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208) stands, for the session that picks it up. That issue upgrades **SpacetimeDSL** to **SpacetimeDB** 2.19.0, with its sub-issues. Like the specs and plans beside it, this file and [`reports/`](reports/) go once the branch is merged.

## Next

- **The spec on migrations:** [#213](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/213). Its brainstorm starts once the maintainer has read the [file storage report](reports/2026-12-21-file-storage.md). It starts from [its section below](#migrations).
- **The branch:** `upgrade-spacetimedb-to-2.19.0`, from `main`'s `8edf7a4`. Every spec lands on it. One release, 0.30.0, and one pull request into `main`, whose title names every spec, follow the last spec.

## The Specs Done

Each spec has its design in [`specs/`](specs/), its record in [`plans/`](plans/) and its report in [`reports/`](reports/). The reports are the files that the maintainer read. Where they name `.tmp`, they mean scratch files that no longer exist.

1. [Upgrade to SpacetimeDB 2.19.0, with the paired unique index and tiered storage](specs/2026-12-18-upgrade-to-spacetimedb-2-19-design.md): `c947565` to `1f7c9a7`.
2. [Accessor instead of name](specs/2026-12-19-accessor-instead-of-name-design.md): `2f7ed7d` to `235e126`.
3. [Unique indices and naming patterns](specs/2026-12-19-unique-index-and-naming-findings-design.md): `3a620e9` to `6c2ef0e`.
4. [Getters and setters](specs/2026-12-19-getters-and-setters-design.md): `d49ffd0` to `92a0485`, and `38e488c`.
5. [Module unit testing](specs/2026-12-19-module-unit-testing-design.md), [#209](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/209): `806cdcb` to `1dfc890`, and `150595b`.
6. [Typed environment variables](specs/2026-12-21-typed-environment-variables-design.md), [#212](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/212): `3615100` to `20d5c9c`.
7. [Outboxes](specs/2026-12-21-outboxes-design.md), [#210](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/210): `bd6b945` to `4fc889a`.
8. [File storage](specs/2026-12-21-file-storage-design.md), [#211](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/211): `1212a87` to `d9d6b2a`.

## The Remaining Specs

They come in this order:

1. [Migrations](#migrations), [#213](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/213).

Each one gets the floor:

- SpacetimeDSL accepts what SpacetimeDB accepts.
- The generated code compiles and works.
- What can't work is refused, with a diagnostic that names the fix.

Each spec documents its feature in the SpacetimeDB reference of [`docs/DOCUMENTATION.md`](../DOCUMENTATION.md).

The first spec decided that `spacetimedsl_derive-input` leaves out the table arguments that SpacetimeDSL doesn't read, such as `cache_policy` and canonical names, until a crate needs one.

### Migrations

- **The floor, as [its spec](specs/2026-12-21-migrations-design.md) settles it:** **SpacetimeDSL** stays out of a migration's way, and the guide's section [Migrations](../DOCUMENTATION.md#migrations) says so, linking **SpacetimeDB**'s docs, since convenience has no place in production data migrations (round 16). A migration writes the rows of a `#[dsl]` table, with their ids and timestamps, through **SpacetimeDB**'s API and a constructor in the table's own module.
- **Not planned:** [#215](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/215), hooks and integrity checks while a migration writes rows (round 17, `3 a`).
- **The facts found** stand in [the spec](specs/2026-12-21-migrations-design.md#facts-found). A `MigrationContext` is no `WriteContext`, which keeps `GetFiles`, and `dsl(ctx)` doesn't take it.

## SpacetimeDB's Side

- **[#6908](https://github.com/clockworklabs/SpacetimeDB/issues/6908):** natively, `ReducerContext::as_read_only()`, `as_anonymous_read_only()` and `ViewContext::as_anonymous()` build view contexts on the host's database, with the default `env`.
  - SpacetimeDSL works around both through `read_only_database_and_environment_of`, in [`src/as_view_context.rs`](../../src/as_view_context.rs).
  - The fix is [#6911](https://github.com/clockworklabs/SpacetimeDB/pull/6911). Its end-to-end test is this repository's branch `e2e-spacetimedb-view-contexts-of-a-reducer`.
    - That branch takes `spacetimedb` from the fork's branch `view-contexts-of-a-reducer-on-2.19.0`, drops the workaround, and runs `./x.sh native-test`.
    - It starts from `150595b`, so it shows the fix's database part only. Rebuilding it from a later head, so that `environment_test` shows the environment part too, was declined after the typed environment variables spec. The fix's own test in SpacetimeDB shows that part without SpacetimeDSL, and a rebuild means a force-push of a branch that #6911 links.
    - It isn't meant to be merged. It stays while #6911 is open.
  - Once a SpacetimeDB release carries the fix, three things follow: require that release, remove `read_only_database_and_environment_of`, and delete the end-to-end branch.
- **[#6909](https://github.com/clockworklabs/SpacetimeDB/issues/6909):** outside a transaction, `TestContext.db`, `view_context()` and `anonymous_view_context()` find tables only by their canonical name.
  - The limit in the guide [Module Unit Testing](../DOCUMENTATION.md#module-unit-testing) links it.
  - The limit goes once #6909 is fixed.
- **[#4439](https://github.com/clockworklabs/SpacetimeDB/issues/4439):** the differences between the context types. [A comment](https://github.com/clockworklabs/SpacetimeDB/issues/4439#issuecomment-7869634802) asks to reopen it, with a table of the context APIs in 2.19.0.
- **For later, in this repository:** [#216](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/216), which puts the runtime's per-context traits on SpacetimeDB's `Ctx*` traits.
