use {
    crate::{
        api::{
            dsl::{
                hook::{
                    HookKind, Operation, SpacetimeDSLMethodHook, SpacetimeDSLMethodHooks, Timing,
                },
                method::{SpacetimeDSLArg, SpacetimeDSLArgType},
                table::SingletonKind,
            },
            runtime,
        },
        internal::dsl::method::naming,
    },
    proc_macro2::TokenStream,
    quote::{format_ident, quote},
    std::collections::BTreeSet,
};

/// What the `before_insert` hook of a table receives.
///
/// Every table hands it the `Create<Table>` request, except a
/// `SingletonKind::WithDefault` table: that one has no create method and therefore no
/// `Create<Table>` struct, so its row reaches the hook whole, the way `upsert_<table>`
/// holds it.
#[derive(Clone, Copy, PartialEq)]
enum InsertedValue {
    CreateRequest,
    WholeRow,
}

impl InsertedValue {
    fn of(singleton: Option<SingletonKind>) -> InsertedValue {
        match singleton {
            Some(SingletonKind::WithDefault) => InsertedValue::WholeRow,
            _ => InsertedValue::CreateRequest,
        }
    }
}

pub fn build(
    table_accessor: &syn::Ident,
    struct_name: &syn::Ident,
    singleton: Option<SingletonKind>,
    declared: &BTreeSet<HookKind>,
) -> SpacetimeDSLMethodHooks {
    let inserted_value = InsertedValue::of(singleton);

    SpacetimeDSLMethodHooks {
        declared: declared
            .iter()
            .map(|&kind| {
                (
                    kind,
                    build_one(kind, table_accessor, struct_name, inserted_value),
                )
            })
            .collect(),
    }
}

fn build_one(
    HookKind { timing, operation }: HookKind,
    table_accessor: &syn::Ident,
    struct_name: &syn::Ident,
    inserted_value: InsertedValue,
) -> SpacetimeDSLMethodHook {
    let function_name = get_function_name(&timing, table_accessor, &operation);

    SpacetimeDSLMethodHook {
        trait_name: naming::hook_trait_name(&function_name),
        function_name,
        function_args: get_function_args(
            &timing,
            table_accessor,
            struct_name,
            &operation,
            inserted_value,
        ),
        return_type: get_return_type(
            &timing,
            &operation,
            table_accessor,
            struct_name,
            inserted_value,
        ),
    }
}

fn get_function_name(
    timing: &Timing,
    table_accessor: &syn::Ident,
    operation: &Operation,
) -> syn::Ident {
    format_ident!(
        "{}_{}_{}",
        timing_word(*timing),
        table_accessor,
        operation_word(*operation)
    )
}

/// `before` or `after`, as `#[dsl(hook(...))]` writes `timing`.
pub fn timing_word(timing: Timing) -> &'static str {
    match timing {
        Timing::Before => "before",
        Timing::After => "after",
    }
}

/// `insert`, `send`, `update`, `delete` or `soft_delete`, as `#[dsl(hook(...))]` writes
/// `operation`.
pub fn operation_word(operation: Operation) -> &'static str {
    match operation {
        Operation::Insert => "insert",
        Operation::Send => "send",
        Operation::Update => "update",
        Operation::Delete => "delete",
        Operation::SoftDelete => "soft_delete",
    }
}

fn get_function_args(
    timing: &Timing,
    table_accessor: &syn::Ident,
    struct_name: &syn::Ident,
    operation: &Operation,
    inserted_value: InsertedValue,
) -> Vec<SpacetimeDSLArg> {
    match (timing, operation) {
        (Timing::Before, Operation::Insert) => match inserted_value {
            InsertedValue::CreateRequest => {
                let arg_type = naming::create_request_struct_name(table_accessor);

                vec![
                    build_dsl_function_arg(),
                    build_function_arg(
                        format_ident!("create_{table_accessor}_request"),
                        quote! { #arg_type },
                    ),
                ]
            }
            InsertedValue::WholeRow => vec![
                build_dsl_function_arg(),
                build_function_arg(
                    format_ident!("new_{table_accessor}"),
                    quote! { #struct_name },
                ),
            ],
        },
        (Timing::Before, Operation::Send) => {
            let arg_type = naming::send_request_struct_name(table_accessor);

            vec![
                build_dsl_function_arg(),
                build_function_arg(
                    format_ident!("send_{table_accessor}_request"),
                    quote! { #arg_type },
                ),
            ]
        }
        (Timing::After, Operation::Insert | Operation::Send) => vec![
            build_dsl_function_arg(),
            build_function_arg(
                format_ident!("new_{table_accessor}"),
                quote! { &#struct_name },
            ),
        ],
        // A soft deletion writes the row rather than removing it, so both its hooks take
        // the shape of the update hooks.
        (Timing::Before, Operation::Update | Operation::SoftDelete) => vec![
            build_dsl_function_arg(),
            build_function_arg(
                format_ident!("old_{table_accessor}"),
                quote! { &#struct_name },
            ),
            build_function_arg(
                format_ident!("new_{table_accessor}"),
                quote! { #struct_name },
            ),
        ],
        (Timing::After, Operation::Update | Operation::SoftDelete) => vec![
            build_dsl_function_arg(),
            build_function_arg(
                format_ident!("old_{table_accessor}"),
                quote! { &#struct_name },
            ),
            build_function_arg(
                format_ident!("new_{table_accessor}"),
                quote! { &#struct_name },
            ),
        ],
        (_, Operation::Delete) => vec![
            build_dsl_function_arg(),
            build_function_arg(
                format_ident!("old_{table_accessor}"),
                quote! { &#struct_name },
            ),
        ],
    }
}

fn get_return_type(
    timing: &Timing,
    operation: &Operation,
    table_accessor: &syn::Ident,
    struct_name: &syn::Ident,
    inserted_value: InsertedValue,
) -> TokenStream {
    let error_type = runtime::spacetimedsl_error_type();

    match (timing, operation) {
        (Timing::Before, Operation::Insert) => {
            let returned_type = match inserted_value {
                InsertedValue::CreateRequest => naming::create_request_struct_name(table_accessor),
                InsertedValue::WholeRow => struct_name.clone(),
            };
            quote! {
                Result<#returned_type, #error_type>
            }
        }
        (Timing::Before, Operation::Send) => {
            let returned_type = naming::send_request_struct_name(table_accessor);

            quote! {
                Result<#returned_type, #error_type>
            }
        }
        (Timing::Before, Operation::Update | Operation::SoftDelete) => quote! {
            Result<#struct_name, #error_type>
        },
        _ => quote! {
            Result<(), #error_type>
        },
    }
}

fn build_function_arg(name: syn::Ident, ty: TokenStream) -> SpacetimeDSLArg {
    SpacetimeDSLArg {
        is_option: false,
        arg_name: name,
        arg_type: SpacetimeDSLArgType::Normal(ty),
    }
}

fn build_dsl_function_arg() -> SpacetimeDSLArg {
    SpacetimeDSLArg {
        is_option: false,
        arg_name: format_ident!("dsl"),
        arg_type: SpacetimeDSLArgType::Normal(runtime::dsl_reference_type()),
    }
}
