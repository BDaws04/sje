use proc_macro2::TokenStream;
use syn::DataEnum;
use quote::quote;

pub fn handle_enum(name: &syn::Ident, data_enum: DataEnum) -> TokenStream {
    let variants = data_enum.variants.iter().map(|v| &v.ident);
    let generated = quote! {
        impl From<&[u8]> for #name {
            fn from(bytes: &[u8]) -> Self {
                match std::str::from_utf8(bytes).unwrap() {
                    #( stringify!(#variants) => #name::#variants, )*
                    _ => panic!("unrecognized side"),
                }
            }
        }
    };
    generated.into()
}