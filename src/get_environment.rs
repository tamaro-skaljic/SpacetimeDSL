/// The environment of the context, whose variables the module declares through
/// `#[spacetimedb::env]`. Code that is generic over [`crate::Context`], such as a hook, reads
/// them through the trait that the declaration generates, such as `dsl.ctx().env().API_KEY()`.
///
/// The environment comes through `dsl.ctx()`, as every other capability does, rather than
/// through a method of the DSL, which would be a second way in.
pub trait GetEnvironment {
    fn env(&self) -> spacetimedb::Environment;
}

macro_rules! impl_get_environment {
    ($context:ident) => {
        impl GetEnvironment for spacetimedb::$context {
            fn env(&self) -> spacetimedb::Environment {
                self.env
            }
        }
    };
}

impl_get_environment!(AnonymousViewContext);

impl_get_environment!(ReducerContext);

impl_get_environment!(TxContext);

impl_get_environment!(ViewContext);
