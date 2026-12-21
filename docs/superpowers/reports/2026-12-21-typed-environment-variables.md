# Typed environment variables: report

**Table of Contents:**

- [Skipped changes](#skipped-changes)
- [What was built](#what-was-built)
- [Checks](#checks)
- [Review](#review)
- [Rulings I made](#rulings-i-made)
- [Questions](#questions)
  - [1. The end-to-end branch of SpacetimeDB's fix](#1-the-end-to-end-branch-of-spacetimedbs-fix)
- [Next](#next)

**Answer Template:**

```md
# Everything

As you recommended.

Yes, but:

## 1. The end-to-end branch of SpacetimeDB's fix

Yes, your recommended `a`, but

> TODO

TODO

---

TODO
```

## Skipped changes

None.

## What was built

Commits `3615100..20d5c9c` on `upgrade-spacetimedb-to-2.19.0`, as [the design](../specs/2026-12-21-typed-environment-variables-design.md) and [the record](../plans/2026-12-21-typed-environment-variables.md) say:

- **`GetEnvironment`:** `fn env(&self) -> spacetimedb::Environment` for the four context types, a supertrait of `Context` and in the prelude, so that a hook reads `dsl.ctx().env().API_KEY()`.
- **The conversions:** the view contexts that `as_view_context()` and `as_anonymous_view_context()` give read the caller's environment beside its database, through `read_only_database_and_environment_of`, which `read_only_database_of` became.
- **The tests:** `examples/test` declares the optional `DEPLOYMENT_REGION`, which the native harness sets. The group `environment_test` reads it in a hook and through each conversion, and a native test reads it in a hook of a procedure's transaction.
  - Before the fixes, the hook didn't compile, and the conversions' reads failed natively with "Error reading environment: ABI call can only be made while in a transaction".
- **The documentation:** the section "Typed Environment Variables" in the guide's SpacetimeDB reference, `GetEnvironment` in its prelude list, the environment in the differences of native tests, and a link in `README.md`'s features.
- **Unchanged:** the generated code, and `docs/MIGRATION.md`, since no module has to change.

## Checks

The full gate on the run's last commit: `./x.sh format` left the tree unchanged, `./x.sh lint` passed, `./x.sh unit-test` gave 69 snapshots, the compile tests and 46 native tests, and `./x.sh test` logged "Test executed successfully!", with `environment_test` reading `None` on the server.

## Review

A self-review of the range's 263 changed lines read every file in full, and found one thing, fixed in `20d5c9c`: the module doc of `environment_test` named only the hook, while the group also reads the environment through the conversions.

## Rulings I made

- The conversions of `TxContext` have no test of their own, since the macro that generates those of `ReducerContext`, which the group tests, generates them too.
  - A regression that only `TxContext`'s expansion shows would go unnoticed until a procedure's view reads the environment natively.

The other rulings are names and wordings, which the diff shows, and stand in the ledger's copy, `.tmp/issue-208-typed-environment-variables/progress.md`.

## Questions

### 1. The end-to-end branch of SpacetimeDB's fix

`e2e-spacetimedb-view-contexts-of-a-reducer`, which [#6911](https://github.com/clockworklabs/SpacetimeDB/pull/6911) links, starts from `150595b`, so it shows the fix's database part only. Its environment part has a test now, `environment_test`, which fails natively without the fix.

- a) I build the branch again from this branch's head, with both parts of the workaround dropped, run its native tests against the fork's branch, and force-push it, which needs the token's authorization for workflow files once more.
- b) It stays as it is.

My recommendation: a.

## Next

The spec on outboxes, [#210](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/210), whose brainstorm starts once you've read this.
