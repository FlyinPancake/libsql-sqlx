use proc_macro::TokenStream;
use quote::quote;
use sqlx_macros_core::query::QueryDriver;

const LIBSQL_DRIVER: QueryDriver = QueryDriver::new::<libsql_sqlx_core::LibSql>();
const LIBSQL_DRIVERS: &[QueryDriver] = &[LIBSQL_DRIVER];

#[proc_macro]
pub fn expand_query(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as sqlx_macros_core::query::QueryMacroInput);

    match sqlx_macros_core::query::expand_input(input, LIBSQL_DRIVERS) {
        Ok(ts) => ts.into(),
        Err(e) => {
            if let Some(parse_err) = e.downcast_ref::<syn::Error>() {
                parse_err.to_compile_error().into()
            } else {
                let msg = e.to_string();
                quote!(::std::compile_error!(#msg)).into()
            }
        }
    }
}
