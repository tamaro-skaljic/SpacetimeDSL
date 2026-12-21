//! The files of the module, which only a context that writes reaches.

use spacetimedb::{ReducerContext, TxContext, files::Files};

/// Reaches the files of the module: on a reducer's context, and on a procedure's transaction,
/// whose `TxContext` dereferences to a `ReducerContext`. A view reaches its files through
/// **SpacetimeDB**'s own `ctx.files()`, which only resolves them.
pub trait GetFiles {
    fn files(&self) -> Files<'_>;
}

impl GetFiles for ReducerContext {
    fn files(&self) -> Files<'_> {
        ReducerContext::files(self)
    }
}

impl GetFiles for TxContext {
    fn files(&self) -> Files<'_> {
        ReducerContext::files(self)
    }
}
