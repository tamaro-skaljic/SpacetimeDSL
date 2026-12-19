use crate::{ContextType, SpacetimeDSLError};

pub trait AsViewContext {
    fn as_view_context(&self) -> Result<spacetimedb::ViewContext, SpacetimeDSLError>;
}

macro_rules! impl_as_view_context_err {
    ($context:ident, $variant:ident) => {
        impl AsViewContext for spacetimedb::$context {
            fn as_view_context(&self) -> Result<spacetimedb::ViewContext, SpacetimeDSLError> {
                Err(crate::get_err(
                    "A View Context is only accessible inside views and reducers",
                    ContextType::$variant,
                ))
            }
        }
    };
}

/// The database of `ctx`, for a view context that **SpacetimeDB** builds on the host's database.
///
/// **SpacetimeDB**'s conversions to view contexts build them on the host's database rather than
/// on the caller's. On a server, the two are the same, while a native test's `TestContext` gives
/// its contexts a test datastore, which the view context then reads too. This goes once a
/// **SpacetimeDB** release builds the view contexts on the caller's database, as
/// [SpacetimeDB#6908](https://github.com/clockworklabs/SpacetimeDB/issues/6908) asks.
pub(crate) fn read_only_database_of(
    ctx: &impl spacetimedb::CtxDbRead,
) -> spacetimedb::LocalReadOnly {
    ctx.db_read_only().clone()
}

macro_rules! impl_as_view_context_ok {
    ($context:ident) => {
        impl AsViewContext for spacetimedb::$context {
            fn as_view_context(&self) -> Result<spacetimedb::ViewContext, SpacetimeDSLError> {
                let mut view_context = self.as_read_only();

                view_context.db = read_only_database_of(self);

                Ok(view_context)
            }
        }
    };
}

impl_as_view_context_err!(AnonymousViewContext, AnonymousView);

impl_as_view_context_ok!(ReducerContext);

impl_as_view_context_ok!(TxContext);

// FIXME: https://github.com/clockworklabs/SpacetimeDB/issues/4439
impl_as_view_context_err!(ViewContext, View);
impl crate::Context for spacetimedb::ViewContext {}
impl crate::ReadContext for spacetimedb::ViewContext {}
