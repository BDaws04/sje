use proc_macro::TokenStream;
use syn::{Data, DeriveInput, Error, parse_macro_input};

mod attribute;
mod enums;
mod sje_types;
mod structs;

use crate::attribute::*;
use crate::enums::*;
use crate::sje_types::*;
use crate::structs::*;

#[proc_macro_derive(Decoder, attributes(sje))]
pub fn decoder_derive(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);

    let sje_attr = ast
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("sje"))
        .map(|attr| attr.parse_args::<SjeAttribute>())
        .transpose()
        .expect("Failed to parse 'sje' attribute");

    match ast.data {
        Data::Enum(data_enum) => handle_enum(&ast.ident, data_enum).into(),
        Data::Struct(data_struct) => {
            handle_struct(&ast.ident, data_struct, sje_attr.expect("sje attribute must be present"))
        }
        _ => panic!("Decoder can only be derived for enums and structs"),
    }
}

#[cfg(test)]
mod tests {
    use syn::{Attribute, Type, parse_quote, parse_str};

    use super::*;
    #[test]
    fn should_parse_sje_field_attribute() {
        let attr: Attribute = parse_quote! {
            #[sje(rename = "foo", len = 12)]
        };

        assert!(attr.path().is_ident("sje"));

        let field: SjeFieldAttribute = attr.parse_args().unwrap();
        assert_eq!(Some("foo".to_string()), field.name);
        assert_eq!(Some(12), field.len);
    }

    fn check_type(ty: &str, ty_override: Option<&str>, expected: Result<&'static str, &str>) {
        let parsed_ty: Type = parse_str(ty).expect("Failed to parse type");
        let result = resolve_type(&parsed_ty, ty_override.map(String::from));

        match (result.clone(), expected) {
            (Ok(actual), Ok(expected_str)) => assert_eq!(actual.as_str(), expected_str),
            (Err(err), Err(expected_err)) => assert!(err.to_string().contains(expected_err)),
            _ => panic!("Unexpected result: {:?}", result),
        }
    }

    #[test]
    fn should_resolve_types() {
        check_type("u64", None, Ok("number"));
        check_type("f64", None, Ok("number"));
        check_type("i32", None, Ok("number"));
        check_type("String", None, Ok("string"));
        check_type("bool", None, Ok("boolean"));
        check_type("String", Some("object"), Ok("object"));
        check_type("Vec<u8>", None, Ok("array"));
        check_type("Vec<Price>", None, Ok("array"));
        check_type("Vec<(Price, Quantity)>", None, Ok("array"));
        check_type("MyStruct", None, Err("Only primitives, String, and Vec are allowed"));
        check_type("Option<u64>", None, Err("Only primitives, String, and Vec are allowed"));
        check_type("Result<String, u8>", None, Err("Only primitives, String, and Vec are allowed"));
    }

    #[test]
    fn should_parse_sje_field_attribute_with_ty_and_offset() {
        let attr: Attribute = parse_quote! {
            #[sje(rename = "bar", len = 8, ty = "u64", offset = 3)]
        };
        let field: SjeFieldAttribute = attr.parse_args().unwrap();
        assert_eq!(Some("bar".to_string()), field.name);
        assert_eq!(Some(8), field.len);
        assert_eq!(Some("u64".to_string()), field.ty);
        assert_eq!(3, field.offset);
    }

    #[test]
    fn should_handle_nested_vec_types() {
        check_type("Vec<Vec<u8>>", None, Ok("array"));
        check_type("Vec<Vec<Price>>", None, Ok("array"));
    }

    #[test]
    fn should_handle_tuple_inside_vec() {
        check_type("Vec<(u64, String)>", None, Ok("array"));
        check_type("Vec<(Price, Quantity)>", None, Ok("array"));
    }

    #[test]
    fn should_fail_for_non_vec_complex_types() {
        check_type("HashMap<String, u64>", None, Err("Only primitives, String, and Vec are allowed"));
        check_type("BTreeSet<u64>", None, Err("Only primitives, String, and Vec are allowed"));
    }
}
