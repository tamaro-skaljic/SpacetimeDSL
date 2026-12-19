# Record: accessor instead of name

Spec: [`docs/superpowers/specs/2026-12-19-accessor-instead-of-name-design.md`](../specs/2026-12-19-accessor-instead-of-name-design.md).

## Run

- Autonomous, on the branch `upgrade-spacetimedb-to-2.19.0`: each green step is committed without a stop, and the whole range gets reviewed at the end.
- The spec on unique indices and naming patterns follows as a run of its own, and one report covers both.
- No push and no pull request: one pull request follows the last spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208).
- The local **SpacetimeDB** 2.19.0 server keeps running.

## Global constraints

- **A step's checks:** `./x.sh format`, then the gates that its change touches: `./x.sh unit-test` for the generator and the recorded output, `./x.sh test` for the runtime module.
- **A task's full gate:** `./x.sh format` changing nothing on a second run, `./x.sh lint`, `./x.sh unit-test` and `./x.sh test`.
- **Recorded output:** a moved snapshot or `.stderr` gets read in `git diff` before its commit. A snapshot that moves where the generated code shouldn't change is a finding.

## Tasks

### Task 1: The accessor forms beside the name forms

- `#[dsl]` takes `plural_accessor` beside `plural_name`, and `unique_index(accessor = ...)` beside `unique_index(name = ...)`. Both forms in one declaration are refused, with the fix: remove the `name` form.
- A diagnostic that asks for a key names its `accessor` form; a diagnostic about a key that the declaration wrote names it as written.
- Red first: one existing fixture switched to the `accessor` forms, refused before the change; its snapshots stay the same after it. A diagnostics test per refusal of both forms.
- Produces for Task 3: the parser knows, for each `plural_*` and `unique_index` key, whether it was written in its `name` form, and where.

### Task 2: The repository takes the accessor forms

- The documentation, `README.md`, the examples, the snapshot fixtures, the diagnostics tests and the contract test take the `accessor` forms, through a script of the run.
- No snapshot moves. The `.stderr` files move only where the switched source shows in them.

### Task 3: The deprecation warnings

- `proc-macro-warning` joins the workspace's dependencies. Each `name` form gets a deprecation warning, spanned at its key, whose note names the replacement.
- `SpacetimeDSLTable::deprecation_warnings: TokenStream` holds them, each inside an anonymous `const` block of its own, so that no two warnings collide, and `spacetimedsl_derive` emits it at module level.
- Red first: a diagnostics test per deprecated form under `#![deny(deprecated)]`, which compiles before the change.
- A snapshot fixture with both deprecated forms. `docs/DOCUMENTATION.md` names the deprecation beside each `accessor` form, and `docs/MIGRATION.md` names the deprecated forms for modules and `deprecation_warnings` for crates building on `spacetimedsl_derive-input`.

### Task 4: The API's names

- `Index::accessor`, `SpacetimeDBTable::accessor`, `plural_accessor` of `SpacetimeDSLTableKind::Normal`, `table_accessor` of `ForeignKey` and of `ReferencingTable`, and `ScheduledFunction { function_path }` with `SpacetimeDBTable::scheduled_function`.
- Red first: the contract test destructures the new names and reads a scheduled procedure's `function_path`.
- `docs/MIGRATION.md` names each rename for crates building on `spacetimedsl_derive-input`.

### Task 5: The generators' internal names

- `singular_table_name` becomes `table_accessor`, and `plural_table_name` becomes `plural_accessor`, in a commit that holds nothing else. No test fails first, since nothing that the generator emits changes; the unchanged snapshots guard it.

## Decisions

- The user's: a deprecation warning through `proc-macro-warning` at each `name` form, and the repository's own code in the `accessor` forms; the API's fields that hold accessors and `ScheduledReducer` renamed in 0.30.0; the internal names renamed in a commit of their own.
- Mine: Task 1 switches one existing fixture as its red test, since its unchanged snapshots also show that both forms generate the same code.
- Mine: a diagnostic about a key that the declaration wrote names it as written, so that the fix points at what the developer sees.
- Mine: each warning stands in an anonymous `const` block of its own, which keeps the warnings' functions from colliding without names built from tables and indices.

## Review focus

- `plural_name` and `plural_accessor` in one `#[dsl]`, or `name` and `accessor` in one `unique_index(...)`: refused, with the fix.
- A diagnostic about `plural_name` on a singleton, written in the deprecated form, names `plural_name`.
- Two tables of one module, and two `unique_index(name = ...)` of one table, each get their warnings, which don't collide.
- One table with `unique_index(name = ...)` and `unique_index(accessor = ...)`: both indices are unique, and only the `name` form warns.
- A table that uses only the `accessor` forms emits no warning item, so its snapshots don't move.
