# Record: getters and setters

Spec: [`docs/superpowers/specs/2026-12-19-getters-and-setters-design.md`](../specs/2026-12-19-getters-and-setters-design.md).

## Run

- Autonomous, on the branch `upgrade-spacetimedb-to-2.19.0`: each green step is committed without a stop, and the whole range gets reviewed at the end.
- A short report follows the run.
- No push and no pull request: one pull request follows the last spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208).
- The local **SpacetimeDB** 2.19.0 server keeps running for the runtime gate.

## Global constraints

- **A step's checks:** `./x.sh format`, then `./x.sh unit-test`.
- **The task's full gate:** `./x.sh format` changing nothing on a second run, `./x.sh lint`, `./x.sh unit-test` and `./x.sh test`.
- **Recorded output:** no snapshot changes; the renamed fixture's snapshots move unchanged.

## Tasks

### Task 1: The second meaning of "accessor" is getters and setters

- The documentation and `README.md` take the headings and words of the design, and `README.md` links the new heading `#getters-and-setters`.
- `spacetimedsl_derive`'s `output::accessor` becomes `output::getter_or_setter`, with `GetterOrSetter` and `GetterOrSetterDefinition`, and the doc comments of `output.rs` and of `spacetimedsl_derive-input` say getters and setters.
- The fixture `restricted_accessor_visibility.rs` becomes `restricted_setter_and_mut_getter_visibility.rs`, with its registration and its snapshot folder, and the doc comment of `rejected_first_table_of_a_struct_with_two_tables.rs` says getters and setters.
- No test fails first, since nothing that the generator emits changes: the unchanged snapshots and `every_fixture_is_registered_under_its_own_name` guard it.

## Decisions

- The user's: the second meaning renamed in the documentation, `README.md` and the code, before 0.30.0; the run autonomous on this branch.
- Mine: the names `output::getter_or_setter`, `GetterOrSetter` and `restricted_setter_and_mut_getter_visibility`, recorded in the design.

## Review focus

- A link to the old heading `#accessor-methods-getterssetters` anywhere in the repository's documentation: none left.
- A use of "accessor" for a column's getters and setters in the documentation, `README.md` or the code: none left, while every use for a table or an index stays.
- The renamed fixture: registered under its own name, and its snapshots unchanged.
