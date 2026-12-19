//! The `#[dsl]` arguments which give an accessor: `plural_accessor = ...` and
//! `unique_index(accessor = ...)`, beside their deprecated forms `plural_name = ...` and
//! `unique_index(name = ...)`, which a later release removes.

use {
    crate::internal::error,
    proc_macro_warning::FormattedWarning,
    proc_macro2::TokenStream,
    quote::{ToTokens, quote},
    spacetime_bindings_macro_input::sym::Symbol,
    std::fmt,
    syn::{Ident, meta::ParseNestedMeta},
};

/// The function a deprecation warning generates, whose name the warning's message shows.
const DEPRECATION_WARNING_FUNCTION_NAME: &str = "deprecated_dsl_argument";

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
    DeprecatedName {
        key: Ident,
        /// The key which replaces it.
        replacement: &'static Symbol,
    },
}

impl AccessorArgument {
    /// Parses the `<key> = <accessor>` which `meta` holds, under a documented key.
    pub fn try_parse(meta: &ParseNestedMeta<'_>) -> syn::Result<AccessorArgument> {
        let key = AccessorKey::Accessor(meta.path.require_ident()?.clone());

        let accessor = meta.value()?.parse()?;

        Ok(AccessorArgument { key, accessor })
    }

    /// Parses the `<key> = <accessor>` which `meta` holds, under a deprecated key, which
    /// `replacement` replaces.
    pub fn try_parse_deprecated(
        meta: &ParseNestedMeta<'_>,
        replacement: &'static Symbol,
    ) -> syn::Result<AccessorArgument> {
        let key = AccessorKey::DeprecatedName {
            key: meta.path.require_ident()?.clone(),
            replacement,
        };

        let accessor = meta.value()?.parse()?;

        Ok(AccessorArgument { key, accessor })
    }

    /// A warning at the key, which names its replacement, when the key is deprecated: the
    /// use of a `#[deprecated]` item, since a proc macro can't emit a warning on stable Rust.
    /// The anonymous `const` block around it keeps its function from colliding with another
    /// warning's, whichever table or argument that comes from.
    fn deprecation_warning(&self) -> Option<TokenStream> {
        let AccessorKey::DeprecatedName { key, replacement } = &self.key else {
            return None;
        };

        let accessor = &self.accessor;

        let warning = FormattedWarning::new_deprecated(
            DEPRECATION_WARNING_FUNCTION_NAME,
            format!("`{key}` is deprecated: use `{replacement} = {accessor}`"),
            key.span(),
        );

        // The warning's `let _ = _w;` binds the unit value of the deprecated constant, which
        // clippy would report at the key, where the warning is spanned.
        Some(quote! {
            #[allow(clippy::let_unit_value)]
            const _: () = {
                #warning
            };
        })
    }
}

impl AccessorKey {
    fn ident(&self) -> &Ident {
        match self {
            AccessorKey::Accessor(key) | AccessorKey::DeprecatedName { key, .. } => key,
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
                AccessorKey::DeprecatedName { .. } => (other, one),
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

/// The deprecation warnings of the arguments which are written under a deprecated key.
pub fn deprecation_warnings<'a>(
    arguments: impl IntoIterator<Item = &'a AccessorArgument>,
) -> TokenStream {
    arguments
        .into_iter()
        .filter_map(AccessorArgument::deprecation_warning)
        .collect()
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
