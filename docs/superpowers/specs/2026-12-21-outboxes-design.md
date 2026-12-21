# Outboxes

A spec of [#208](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/208), after [typed environment variables](2026-12-21-typed-environment-variables-design.md), for [#210](https://github.com/tamaro-skaljic/SpacetimeDSL/issues/210). **SpacetimeDSL** 0.30.0 releases it with the other specs of #208.

## Why

- **SpacetimeDB** 2.19.0 brought outboxes, from its pull requests [#6375](https://github.com/clockworklabs/SpacetimeDB/pull/6375), [#6376](https://github.com/clockworklabs/SpacetimeDB/pull/6376) and [#6460](https://github.com/clockworklabs/SpacetimeDB/pull/6460): `#[spacetimedb::table(accessor = ..., outbox(receiver::reducer))]` turns each row into a call of a reducer of another database, which **SpacetimeDB** delivers once the transaction commits.
- A `#[dsl]` outbox with `method(update = false, delete = false)` compiles and works today, as [the spike](#the-spike) showed. One that leaves `delete` to its default fails inside the expansion with ``no method named `delete` found for struct `UniqueColumnReadOnly` ``, which names no fix.
- #208 gives every feature its floor, and outboxes a name for sending on top of it.

## Facts Found

- **The declaration:** an outbox needs a `#[primary_key] #[auto_inc]` column of type `u64`, the message's ID, and a `#[target]` column of type `receiver::Identity`, the receiving database. `#[param(name = ...)]` maps a column to a parameter of another name. **SpacetimeDB** refuses an outbox that is also scheduled.
- **The receiver's bindings:** `spacetime generate --lang rust --bindings module --module-path <receiver> --out-dir <dir>` writes `<dir>/mod.rs`, with the newtype `Identity`, the type-check macros that the table macro calls, and the remote reducer with its signature hash.
  - The sending crate declares that file as a module of its own, since its type-check macros are `pub(crate)`.
  - In 2.19.0, a module can't send to itself.
- **The handle:** `ctx.db.<accessor>()` inserts, counts and iterates rows, and looks them up through read-only indices. It has no update and no delete.
- **Delivery:** once the transaction commits, **SpacetimeDB** sends the rows of each target in order and retries until it gets a result. A reducer with `#[reducer(on_result(<accessor>))]` then gets the row and a `Result<(), String>`. Then **SpacetimeDB** deletes the row itself, outside module code, so no hook, cascade or integrity check of **SpacetimeDSL** sees that deletion.
- **The shorthand:** `spacetimedb::outbox!(receiver::reducer)` declares a table without a struct, which `#[dsl]` can't stand on.

### The Spike

A throwaway worktree added a receiver module, its generated bindings and a `#[dsl]` outbox to the test module:

- With `method(update = false, delete = false)`, the outbox compiled, `create_*` and `count_of_all_*` worked, and a native test inserted into it, without a delivery.
- A publish of the sender didn't need the receiver: it succeeded before the receiver existed.
- On the local server, the receiver got the message that it accepted, the sender's `on_result` reducer recorded `Ok(())` for it and the receiver's `Err` for the one that it refused, and the outbox was empty again, all within 5 seconds.
- The target's identity came in as an argument of a reducer, written as `0x` and its hex digits.

## Goals

- A `#[dsl]` outbox gets the methods of **SpacetimeDSL** that its handle supports, named for sending: `send_<accessor>` with `Send<Table>`, the read methods, and the hooks `before(send)` and `after(send)`.
- Every configuration that an outbox can't support fails to compile, with a diagnostic that names the fix.
- **SpacetimeDSL**'s own tests send natively and on a server, where a receiver gets the messages, and an `on_result` reducer sees their results.

## Non-goals

- Foreign keys from or to an outbox: both are refused.
- Anything for the shorthand `spacetimedb::outbox!(...)`, which has no struct.
- Anything for `on_result` reducers beyond what every reducer gets: `dsl(ctx)` works there as anywhere.
- Cancelling pending messages, which the handle can't delete.

## Anti-goals

- A second way to send, such as `create_*` beside `send_*`.
- A reference to a delivered row, which **SpacetimeDB** deleted unnoticed.

## Approaches

- **`send` for the method, its argument and the hooks, picked by you** (round 12, `1 a`): one word for the act, wherever an outbox's developer meets it.
- **`send` for the method and its argument, while the hooks keep `insert`:** declined (round 12, `1 b`).
- **`send` for the method only:** declined (round 12, `1 c`).
- **Foreign keys from an outbox:** declined in round 12, although round 1 had put them above the floor.
  - `on_delete = Error` and `Ignore` could have worked, since they only look the outbox's rows up. `Delete`, `SoftDelete` and `SetZero` can't, since they delete or write those rows.
- **A receiver module whose deliveries the server run checks, picked by you** (round 12, `2 b`): the test shows what a developer relies on, from `send_*` to `on_result`.
- **A receiver module without that check:** declined (round 12, `2 a`).
- **Compile tests with hand-written bindings:** declined (round 12, `2 c`), since they'd test no runtime, and any change of **SpacetimeDB**'s generated bindings would break their stand-ins.
- **A name in the API of `spacetimedsl_derive-input` that covers create and send,** such as `insert` and `insert_dsl_method_arg` for `SpacetimeDSLTableMethods::create` and `SpacetimeDSLTable::create_dsl_method_arg`: declined after the final review (the report's question 1, `a`). `Operation::Insert` and `Operation::Send` tell the two apart, so `insert` would name one of them; the fields keep their names, and their docs say that they hold `send_<accessor>` and `Send<Table>` on an outbox.

## Design

### Declaring an Outbox

```rust
#[spacetimedsl::dsl(
    plural_accessor = shipment_requests,
    method(update = false, delete = false),
    hook(before(send))
)]
#[spacetimedb::table(accessor = shipment_request, outbox(warehouse::request_shipment))]
pub struct ShipmentRequest {
    #[primary_key]
    #[auto_inc]
    #[create_wrapper]
    id: u64,

    #[target]
    warehouse: warehouse::Identity,

    order_id: u64,
}
```

`#[target]` and `#[param(name = ...)]` pass through.

### What It Generates

- **Sending:** `send_<accessor>(Send<Table> { ... })` in place of `create_<accessor>`, where `Send<Table>` holds what `Create<Table>` would. The checks that run on `create_*`, such as those of a unique multi-column index or a `#[disallow]` rule, run on `send_*`.
- **Reading:** the read methods, as for other tables, such as `get_<accessor>_by_<column>`, `get_all_<plural>` and `count_of_all_<plural>`.
- **Hooks:** `hook(before(send))` and `hook(after(send))`, whose functions `before_<accessor>_send` and `after_<accessor>_send` implement `Before<Table>SendHook` and `After<Table>SendHook`, shaped as the insert hooks.
- **Errors:** the errors of `send_*` say send, through a new variant `Action::Send` of the runtime's `spacetimedsl::error::Action`, and the `#[disallow]` messages of an outbox say send where those of other tables say create (round 13, question 1, as I recommend it).

### The API of `spacetimedsl_derive-input`

It names the outbox and the send operation, as one word per concept asks: `Operation::Send`, `HookKind::BEFORE_SEND` and `HookKind::AFTER_SEND`, and the outbox on `SpacetimeDBTable`. The data transfer contract tests follow. My call, since the earlier specs of 0.30.0 recorded their changes of that API in `docs/MIGRATION.md` too.

### What It Refuses

Each with a diagnostic that names the fix, in the style of the existing ones. My calls, from round 12's:

- **The methods:** an outbox writes out `method(update = false, delete = false)`. `update = true`, `delete = true`, `delete` left to its default, and any mention of `soft_delete` are refused.
- **The hooks:** an outbox takes `before(send)` and `after(send)`, and refuses `before(insert)` and `after(insert)`, while any other table refuses `send`. The hooks of update, delete and soft delete are refused already, since they need their methods.
- **Foreign keys:** a `#[foreign_key]` on a column of an outbox, a `#[referenced_by]` on an outbox, and a `#[foreign_key]` of another table that references an outbox. The last needs a refusal of its own, since the existing one would ask for the `#[referenced_by]` that the outbox refuses.

### Tests

- **The receiver:** a module of ours in the workspace, such as `examples/test-receiver`, with a reducer that records what it gets and refuses some inputs, so that both outcomes reach `on_result`. Its bindings, which **SpacetimeDB**'s CLI generates, are committed in `examples/test`, and an `./x.sh` command regenerates them.
- **The runtime group:** sends messages through `send_*`, through a `before(send)` hook, and reads them back, natively and on the server. It finds the receiver's identity in the environment of `Env`, which the native harness and the server's publish set.
- **The server's check:** `./x.sh test` publishes the receiver first and the test module with the receiver's identity. After `tester`, it waits, against a deadline, until the receiver has the accepted messages, the sender's `on_result` reducer has recorded each outcome, and the outbox is empty, and fails otherwise.
- **The refusals:** a compile test each, whose file reaches the receiver's bindings through `#[path]`, since a compile test is a crate of its own.
- **The generated code:** a snapshot fixture of an outbox, with its hooks.

### Documentation

- A section "Outboxes" in the SpacetimeDB reference of `docs/DOCUMENTATION.md`: the declaration, the receiver's bindings, what's generated and refused, `on_result`, and the shorthand's limit.
- A link in `README.md`'s features.
- Notes in `docs/MIGRATION.md`, under 0.29 → 0.30:
  - **For modules:** a `match` on `Action` needs an arm for `Action::Send`.
  - **For crates building on `spacetimedsl_derive-input`:** its items that name the outbox and the send operation.

## Left to the Builder

- The wording of the diagnostics.
- The `./x.sh` command that regenerates the bindings, and how `./x.sh test` reads the receiver's identity and waits for the deliveries.
- The names of the receiver, its reducer, the test's tables, reducers and environment variable.
- How a `#[foreign_key]` learns that the table it references is an outbox, such as through a marker trait like the existing ones.
