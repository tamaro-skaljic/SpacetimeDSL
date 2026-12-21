use crate::{
    ContextType, SpacetimeDSLError, as_view_context::read_only_database_and_environment_of,
};

pub trait AsAnonymousViewContext {
    fn as_anonymous_view_context(
        &self,
    ) -> Result<spacetimedb::AnonymousViewContext, SpacetimeDSLError>;
}

macro_rules! impl_as_anonymous_view_context_err {
    ($context:ident, $variant:ident) => {
        impl AsAnonymousViewContext for spacetimedb::$context {
            fn as_anonymous_view_context(
                &self,
            ) -> Result<spacetimedb::AnonymousViewContext, SpacetimeDSLError> {
                Err(crate::get_err(
                    "An Anonymous View Context is only accessible from a reducer context",
                    ContextType::$variant,
                ))
            }
        }
    };
}

macro_rules! impl_as_anonymous_view_context_ok {
    ($context:ident) => {
        impl AsAnonymousViewContext for spacetimedb::$context {
            fn as_anonymous_view_context(
                &self,
            ) -> Result<spacetimedb::AnonymousViewContext, SpacetimeDSLError> {
                let mut anonymous_view_context = self.as_anonymous_read_only();

                (anonymous_view_context.db, anonymous_view_context.env) =
                    read_only_database_and_environment_of(self);

                Ok(anonymous_view_context)
            }
        }
    };
}

// FIXME: https://github.com/clockworklabs/SpacetimeDB/issues/4439
impl_as_anonymous_view_context_err!(AnonymousViewContext, AnonymousView);

impl_as_anonymous_view_context_ok!(ReducerContext);

impl_as_anonymous_view_context_ok!(TxContext);

impl AsAnonymousViewContext for spacetimedb::ViewContext {
    fn as_anonymous_view_context(
        &self,
    ) -> Result<spacetimedb::AnonymousViewContext, SpacetimeDSLError> {
        let mut anonymous_view_context = self.as_anonymous();

        (anonymous_view_context.db, anonymous_view_context.env) =
            read_only_database_and_environment_of(self);

        Ok(anonymous_view_context)
    }
}

impl crate::Context for spacetimedb::AnonymousViewContext {}

impl crate::ReadContext for spacetimedb::AnonymousViewContext {}
