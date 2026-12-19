//! The `#[dsl]` arguments which give an accessor: `plural_accessor = ...` and
//! `unique_index(accessor = ...)`, beside their deprecated forms `plural_name = ...` and
//! `unique_index(name = ...)`, which a later release removes.

use {
    crate::internal::error,
    proc_macro2::TokenStream,
    quote::{ToTokens, quote},
    std::fmt,
    syn::{Ident, meta::ParseNestedMeta},
};

/// An accessor which a `#[dsl]` argument gives, with the key it is written under.
#[derive(Clone)]
pub struct AccessorArgument {
    pub key: AccessorKey,
    pub accessor: Ident,
}

/// The key of an [`AccessorArgument`] the way the declaration writes it, so that a diagnostic
/// names it the same way.
#[derive(Clone)]
pub enum AccessorKey {
    /// `plural_accessor` or `accessor`.
    Accessor(Ident),
    /// `plural_name` or `name`.
    DeprecatedName(Ident),
}

impl AccessorArgument {
    /// Parses the `<key> = <accessor>` which `meta` holds, whose key has the given `form`.
    pub fn try_parse(
        meta: &ParseNestedMeta<'_>,
        form: fn(Ident) -> AccessorKey,
    ) -> syn::Result<AccessorArgument> {
        let key = form(meta.path.require_ident()?.clone());

        let accessor = meta.value()?.parse()?;

        Ok(AccessorArgument { key, accessor })
    }
}

impl AccessorKey {
    fn ident(&self) -> &Ident {
        match self {
            AccessorKey::Accessor(key) | AccessorKey::DeprecatedName(key) => key,
        }
    }
}

/// The accessor of an argument which gives it under its key or under its deprecated form.
/// Both at once say the same twice, so the deprecated one is refused, wherever it stands.
pub fn try_to_take_either(
    one: Option<AccessorArgument>,
    other: Option<AccessorArgument>,
) -> syn::Result<Option<AccessorArgument>> {
    match (one, other) {
        (Some(one), Some(other)) => {
            let (accessor, deprecated_name) = match one.key {
                AccessorKey::DeprecatedName(_) => (other, one),
                AccessorKey::Accessor(_) => (one, other),
            };

            Err(error::accessor_given_in_both_forms(
                &accessor,
                &deprecated_name,
            ))
        }
        (one, other) => Ok(one.or(other)),
    }
}

/// `<key> = <accessor>`, the way the declaration writes it.
impl fmt::Display for AccessorArgument {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} = {}", self.key, self.accessor)
    }
}

impl fmt::Display for AccessorKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.ident().fmt(formatter)
    }
}

/// `<key> = <accessor>`, whose spans underline the argument where the declaration writes it.
impl ToTokens for AccessorArgument {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let key = self.key.ident();

        let accessor = &self.accessor;

        tokens.extend(quote!(#key = #accessor));
    }
}
