use crate::{ContextType, SpacetimeDSLError, get_environment::GetEnvironment};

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

/// The database and the environment of `ctx`, for a view context that **SpacetimeDB** builds
/// on the host's database, with the default environment.
///
/// **SpacetimeDB**'s conversions to view contexts give them the host's database and the default
/// environment, which reads the host's, rather than the caller's. On a server, they are the
/// same, while a native test's `TestContext` gives its contexts a test datastore and a test
/// environment, which the view context then reads too. This goes once a **SpacetimeDB** release
/// builds the view contexts from the caller's database and environment, as
/// [SpacetimeDB#6908](https://github.com/clockworklabs/SpacetimeDB/issues/6908) asks and
/// [SpacetimeDB#6911](https://github.com/clockworklabs/SpacetimeDB/pull/6911) does.
pub(crate) fn read_only_database_and_environment_of(
    ctx: &(impl spacetimedb::CtxDbRead + GetEnvironment),
) -> (spacetimedb::LocalReadOnly, spacetimedb::Environment) {
    (ctx.db_read_only().clone(), ctx.env())
}

macro_rules! impl_as_view_context_ok {
    ($context:ident) => {
        impl AsViewContext for spacetimedb::$context {
            fn as_view_context(&self) -> Result<spacetimedb::ViewContext, SpacetimeDSLError> {
                let mut view_context = self.as_read_only();

                (view_context.db, view_context.env) = read_only_database_and_environment_of(self);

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
