use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, ItemFn, LitStr, parse_macro_input};

#[proc_macro_attribute]
pub fn validate(ann: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);

    let fn_name = &input.sig.ident;

    let block = &input.block;

    let result = quote! {

        fn #fn_name (&self){

            println!("Validating user information...");

            if self.name.is_empty() {
                println!("Validation failed: name is empty.");
            } else {
                println!("Validation passed: name is valid.");
            }

            if self.age < 18 || self.age > 120 {
                println!("Validation failed: age must be between 18 and 120.");
            } else {
                println!("Validation passed: age is valid.");
            }

            #block

        }
    };

    TokenStream::from(result)
}
