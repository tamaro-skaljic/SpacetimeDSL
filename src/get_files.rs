//! The files of the module, which only a context that writes reaches.

use spacetimedb::{ReducerContext, TxContext, files::Files};

/// Reaches the files of the module: on a reducer's context, and on a procedure's transaction,
/// whose `TxContext` dereferences to a `ReducerContext`. A view reaches its files through
/// **SpacetimeDB**'s own `ctx.files()`, which only resolves them.
///
/// Unlike the other `Get*` traits, it has no implementation that fails on the views, so that a
/// call that could only fail there doesn't compile, and `files()` returns no `Result`, which
/// every hook would handle for a context without files. A counterpart that only resolves files,
/// for code that is generic over [`crate::ReadContext`], waits until such code needs one.
pub trait GetFiles {
    fn files(&self) -> Files<'_>;
}

impl GetFiles for ReducerContext {
    fn files(&self) -> Files<'_> {
        ReducerContext::files(self)
    }
}

// No test runs this implementation: the server run calls reducers only, and natively,
// SpacetimeDB's stubs fail every call of the files.
impl GetFiles for TxContext {
    fn files(&self) -> Files<'_> {
        ReducerContext::files(self)
    }
}
