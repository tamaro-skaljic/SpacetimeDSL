# Record: upgrade to SpacetimeDB 2.19.0, with the paired unique index and tiered storage

Spec: [`docs/superpowers/specs/2026-12-18-upgrade-to-spacetimedb-2-19-design.md`](../specs/2026-12-18-upgrade-to-spacetimedb-2-19-design.md).

## Run

- Autonomous, on the branch `upgrade-spacetimedb-to-2.19.0`: each green step is committed without a stop, and the whole range gets reviewed at the end.
- No push and no pull request at its end: one pull request follows the last spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208).
- A local **SpacetimeDB** 2.19.0 server runs for the whole run.

## Global constraints

- **A step's checks:** `./x.sh format`, then the gates that its change touches: `./x.sh unit-test` for the generator and the recorded output, `./x.sh test` for the runtime module.
- **A task's full gate:** `./x.sh format` changing nothing on a second run, `./x.sh lint`, `./x.sh unit-test` and `./x.sh test`.
- **Recorded output:** a moved snapshot or `.stderr` gets read in `git diff` before its commit, and nothing unexpected goes in.
- **Kinds of tests:** a newly accepted input gets a snapshot fixture and a table of the runtime module; changed generated code gets snapshots and a runtime group.

## Tasks

### Task 1: SpacetimeDB 2.19.0 and the newly accepted table arguments

- A snapshot fixture whose table carries `cache_policy = ...`, a canonical `name = "..."`, and an index with a canonical `name = "..."` that `#[dsl(unique_index(name = ...))]` names by its accessor. Red: the input crate 2.10.1 refuses it.
- The bumps: `spacetimedb` and `spacetime-bindings-macro-input` to `=2.19.0`, and **SpacetimeDSL**'s crates to 0.30.0, in the files of #207.
- `wrapper_optional_unique_index.stderr` regenerated, red first after the bump.
- A table of the runtime module carrying the same arguments, with a group that creates and reads a row.
- `docs/DOCUMENTATION.md`: the versions, and `cache_policy` and `name` in the table options.
- Produces for Task 2: the input crate 2.19.0, whose `IndexArg::table_handle_method` Task 2 reads.

### Task 2: The paired unique index

- `api::db::index::Index` gains `table_handle_method: Ident`, filled by `Index::map` from `IndexArg::table_handle_method`. `Index::name` stays the accessor.
- The generated code takes it wherever it calls an index's method on a table handle or a view handle, and wherever it builds a DSL method's name from an index: the index shape that the lookup, removal and update generators share, the update's call, and the cascade's lookup of the referencing rows.
- Red first: the data-transfer contract test reads `table_handle_method` of a paired index, and the runtime module gets a group whose tables don't compile before the change.
- Snapshot fixtures: a `#[unique]` column paired with an `index(...)`, and a `#[primary_key]` column paired with one. Every existing snapshot stays as it is.
- The runtime group: create, find and delete through a paired unique index; find, update and delete through a paired primary key; a cascade from a referenced table into a paired unique foreign key column; and a read through the read-only DSL of a view.
- `docs/MIGRATION.md`: a section 0.29 → 0.30 for crates building on `spacetimedsl_derive-input`, on `Index::table_handle_method`. `docs/DOCUMENTATION.md`: a paired index's methods take the column's name.

## Decisions

- The user's: support the paired index rather than refuse it; the DSL methods of a paired index named after the table handle's method; `cache_policy` and the canonical names left out of `spacetimedsl_derive-input`; one release, 0.30.0, after the last spec of #208; this run autonomous on this branch.
- Mine: the version bump to 0.30.0 happens in this spec, as in the upgrades before it.
- Mine: the cascade's lookup of referencing rows takes `table_handle_method` too, since it calls the same index method that the spec names.

## Review focus

- A `#[primary_key]` paired with `index(accessor = by_id, ...)` on a table that soft-deletes, updates and is referenced: every call goes through `id()`, and the wrapper's lookup `get_<table>_by_id` exists.
- A `#[unique]` foreign key column paired with an `index(...)`: deleting the referenced row runs the cascade through the paired index.
- A view's read-only DSL on a paired index calls the view handle's method named after the column.
- A paired index of the kinds `hash(...)` and `direct(...)` takes the column's name as a B-tree does.
- A multi-column index with a canonical `name = "..."`, named by its accessor in `#[dsl(unique_index(name = ...))]`, stays a unique multi-column index.
