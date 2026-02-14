use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, ItemFn, LitStr, parse_macro_input};

#[proc_macro]
pub fn str_with_len(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let input_str = input.value();

    let len = input_str.len();

    let output = quote! {
        (#len , #input_str)
    };

    output.into()
}

#[proc_macro_attribute]
pub fn log_input(ann: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemFn);

    let ann_str = ann.to_string();

    let fn_name = &input.sig.ident;

    let args = input.sig.inputs.iter().map(|arg| match arg {
        syn::FnArg::Typed(pat_type) => {
            if let syn::Pat::Ident(ident) = &*pat_type.pat {
                let arg_value = &ident.ident;
                quote! { #arg_value }
            } else {
                quote! {}
            }
        }
        _ => quote! {},
    });

    let log_stmt = quote! {
        println!("{}: Calling function '{}' with args: {:?}", #ann_str, stringify!(#fn_name), (#(#args),*));
    };

    let original_body = input.block;

    input.block = Box::new(syn::parse_quote!({
        #log_stmt
        #original_body
    }));

    let output = quote! {
        #input
    };

    output.into()
}

#[proc_macro_derive(Hello)]
pub fn derive_hello(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = &input.ident;

    let expanded = quote! {
        pub trait Hello {
            fn hello(&self);
        }

        impl Hello for #name {
            fn hello(&self) {
                println!("Hello from {}!", stringify!(#name));
            }
        }
    };

    TokenStream::from(expanded)
}
