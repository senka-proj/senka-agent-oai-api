//! lib.rs
//! 
//! implement marco `#[as_tool]` for tool calling simplification
//! 
//! usage:
//! ``rs
//! #[as_tool]
//! /// tool descriptions here
//! async fn tool_name(
//!     #[arg(desc = "arg1 description")]
//!     tool_arg1: u32,
//!     #[arg(desc = "arg2 description")]
//!     tool_arg2: String
//! ) -> String {
//!     /// insert your logics
//! } 
//! ```
//! 
//! then marco would generate full information about this tool `<tool_name>`
//! 


extern crate proc_macro;

use proc_macro::TokenStream;
use quote::{quote, format_ident};
use syn::{
    Attribute, FnArg, ItemFn, Lit, LitStr, Meta, Pat, PatType, ReturnType, Type, parse_macro_input, punctuated::Punctuated, token::Comma
};


#[proc_macro_attribute]
/// marco: generate a *tool* from a *method*
/// usage:
/// ``rs
/// #[as_tool]
/// /// tool descriptions here
/// async fn tool_name(
///     #[arg(desc = "arg1 description")]
///     tool_arg1: u32,
///     #[arg(desc = "arg2 description")]
///     tool_arg2: String
/// ) -> String {
///     /// insert your logics
/// } 
/// ```
/// ---
/// note:
/// `_attr` - the attributes of the *method*
/// `item` - the presentation of the *method*; TokenStream is a low-level concept in complier-time for customized operation just like our `as_tool` macro
/// return - at last we should put the addition content(the new structs, new methods and so on) back to the compling flow
pub fn as_tool(_attr: TokenStream, item: TokenStream) -> TokenStream {

    // as we know `as_tool` is used for certain methods
    // so we forcely translate the blurred concept `item` to a method
    let func = parse_macro_input!(item as ItemFn);

    // func without `as_tool` macro addressing -> AVOID RECURSSION; for including into `quote!{}`
    let mut pure_func = func.clone();
    pure_func.attrs.retain( |attr| !attr.path().is_ident("as_tool") );

    for arg in &mut pure_func.sig.inputs {
        if let FnArg::Type(pat_type) = arg {
            pat_type.attrs.retain( |attr| !attr.path().is_ident("arg") );
        }
    }
    // ---

    // 1. extract method name -> tool name
    let fn_name = &func.sig.ident;
    let fn_name_str = fn_name.to_string();

    // 2. extract method description -> tool desc
    let fn_description = extract_doc_string(&func.attrs);

    // 3. check if the method is async
    let is_async = func.sig.asyncness.is_some();

    // 4. extract method return type -> tool return type
    let return_type = match &func.sig.output {
        // `quote!{}` marco would construct codes in the slash as TokenStream
        syn::ReturnType::Default => quote! { () },
        syn::ReturnType::Type(_, ty) => quote! { #ty },
    };

    // 5. analyze params
    let mut param_defs = Vec::new();
    let mut param_names = Vec::new();
    let mut param_types = Vec::new();
    let mut required_params = Vec::new();

    for arg in &func.sig.inputs {
        if let FnArg::Typed(pat_type) = arg {
            let PatType { pat, ty, attrs, colon_token } = pat_type;

            let param_name = if let Pat::Ident(pat_ident) = pat.as_ref() {
                pat_ident.ident.to_string()
            } else {
                continue;
            };

            let param_desc = extract_arg_desc(attrs).unwrap_or_else( || param_name.clone() );

            let is_required = !is_option_type(ty.as_ref());

            let json_type = rust_type_to_json_type(ty.as_ref());

            let param_ident = syn::Ident::new(&param_name, proc_macro2::Span::call_site());
            param_names.push(param_ident);
            param_types.push(ty.as_ref().clone());

            param_defs.push(quote! {
                ::oai_api::tool::PropertyDefinition {
                    r#type: #json_type.to_string(),
                    description: #param_desc.to_string(),
                }
            });

            if is_required {
                required_params.push(param_name);
            }

        }
    }

    let struct_name = to_pascal_case(&fn_name_str) + "Tool";
    let struct_ident = syn::Ident::new(&struct_name, proc_macro2::Span::call_site());
    let reg_fn_name = syn::Ident::new(&format!("{}_tool", fn_name_str), proc_macro2::Span::call_site());

    let expanded_code = quote! {
        #pure_func

        struct #struct_ident;

        impl ::oai_api::tool::ToolDefinition for #struct_ident {
            fn definition(&self) -> ::oai_api::tool::ToolDefinition {
                r#type: "function".to_string(),
                function: ::oai_api::tool::FunctionDefinition {
                    name: #fn_name_str.to_string(),
                    description: #fn_description.to_string(),
                    parameters: ::oai_api::tool::ParametersDefinition {
                        r#type: "object".to_string(),
                        properties: {
                            let mut m = std::collections::HashMap::new();
                            #(
                                m.insert(
                                    stringify!(#param_names).to_string(),
                                    #param_defs
                                );
                            )*m
                        },
                        required: vec![#(#required_params.to_string()), *]
                    }
                }
            }

            fn call(
                &self,
                args: ::serde_json::Value,
            ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<::serde_json::Value, ::oai_api::tool::ToolError>> + Send + '_>> {
                Box::pin( async move {
                    #[derive(::serde::Deserialize)]
                    struct __Args {
                        #(
                            #param_names: #param_types
                        )*
                    }
                    
                    let __args: __Args = ::serde_json::from_value(args)
                        .map_err( |e| ::oai_api::ToolError::ArgsParseError(e.to_string()))?;

                    let __result = #fn_name(
                        #(__args.#param_names,)*
                    ).await;

                    ::serde_json::to_value(__result)
                        .map_err( |e| ::oai_apiL::ToolError::ResultSerializeError(e.to_string()))
                } )
            }

            pub fn #reg_fn_name() -> std::sync::Arc<dyn ::oai_api::Tool> {
                std::sync::Arc::new(#struct_ident)
            }

        }
    };

    TokenStream::from(expanded_code)
}


/// helper: extract description from `#[arg(desc = "<desc>")]`
/// attrs - see docs of Attribute; it represents annotations like `#[str1(str2 = "xxx")]`
fn extract_arg_desc(attrs: &[Attribute]) -> Option<String> {
    for attr in attrs {
        // attr.path() - see docs; it returns the analyzation of certain macro
        // .is_ident() - it compares the `str1` with the param, which is what we need to post in high-level tool definition -- attribute `arg`
        if attr.path().is_ident("arg") {
            // extract meta `str2 = "xxx"`; maybe more
            if let Ok(Meta::NameValue(meta)) = attr.parse_args::<Meta>() {
                // extract; check if the param is `desc`, what we need
                if meta.path.is_ident("desc") {
                    // extract the value `"xxx"` of the meta
                    if let syn::Expr::Lit(expr_lit) = meta.value {
                        // but expr_lit is a wrapper included the str,
                        // so we need to extract `expr_lit.lit` more
                        if let Lit::Str(lit_str) = expr_lit.lit {
                            // here is the value `"xxx"`
                            return Some(lit_str.value())
                        }
                    }
                }
            }
        }
    }
    // some of among conditions didn't pass
    // -> the `attr` and fields in it IS NOT WHAT WE EXPECTED; it's about other's analyzing 
    None
}


/// pre-knowledge:
/// ```rs
/// /// hello world
/// fn fn1() -> u32 { 4 }
/// ```
/// doc `/// hello world` would be converted to `#[doc = "hello"]` ONLY IN syn -> AST
/// so we need to extract the attr like `extract_arg_desc`.
/// ---
/// helper: extract description from docstring
/// attrs - see docs; see fn above
fn extract_doc_string(attrs: &[Attribute]) -> Option<String> {
    for attr in attrs {
        if attr.path().is_ident("doc") {
            if let Ok(Meta::NameValue(meta)) = attr.parse_args::<Meta>() {
                if let syn::Expr::Lit(expr_lit) = meta.value {
                    if let Lit::Str(lit_str) = expr_lit.lit {
                        return Some(lit_str.value())
                    }
                }
            }
        }
    }
    None
}


/// helper: check if sth's type is Option<T>
fn is_option_type(ty: &Type) -> bool {
    // extract type path
    if let Type::Path(type_path) = ty {
        // extract the last field which is the real type
        if let Some(segment) = type_path.path.segments.last() {
            return segment.ident == "Option"
        }
    }
    // not at all
    false
}


/// helper: translate rust type to json type
/// ---
/// note: which means we could ONLY define variables whose type is selected in the below;
/// nvm, we could define more parameters instead of passing a complex(or not lol) struct as a parameter
/// it's better for sure
fn rust_type_to_json_type(ty: &Type) -> String {
    match ty {
        Type::Path(type_path) => {
            let last=type_path.path.segments.last().unwrap(); // confuse: why unwrap    
            match last.ident.to_string().as_str() {
                // 1. string
                "String" | "str" | "char" => "string",
                // 2. integer
                "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" => "integer",
                // 3. number
                "f32" | "f64" => "number",
                // 4. boolean
                "bool" => "boolean",
                "Option" => {
                    if let syn::PathArguments::AngleBracketed(args) = &last.arguments {
                        if let Some(syn::GenericArgument::Type(inner)) = args.args.first() {
                            return rust_type_to_json_type(inner);
                        }
                    }
                    // ATTENTION: FALLBACK
                    "string"
                },
                // ATTENTION: FALLBACK
                _ => "string",
            }
        }
        _ => "string",
    }.to_string()
}


/// helper: translate snake_case string into PascalCase String
fn to_pascal_case(s: &str) -> String {
    s.split('_')
        .map( |word| {
            let mut c = word.chars();
            // grab the first character to uppercase
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().to_string() + c.as_str(),
            }
        } )
        .collect()
}
