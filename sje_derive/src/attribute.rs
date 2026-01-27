use proc_macro2::Span;
use std::str::FromStr;
use syn::{
    Ident, LitBool, LitInt, LitStr, Token,
    parse::{Parse, ParseStream},
};

#[derive(Debug, Copy, Clone)]
#[allow(dead_code)]
pub enum SjeType {
    Object,
    Array,
    Tuple,
    Union,
}

impl FromStr for SjeType {
    type Err = syn::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "object" => Ok(SjeType::Object),
            "array" => Ok(SjeType::Array),
            "tuple" => Ok(SjeType::Tuple),
            "union" => Ok(SjeType::Union),
            _ => Err(syn::Error::new(Span::call_site(), "expected 'object', 'array', 'tuple' or 'union'")),
        }
    }
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct SjeAttribute {
    pub sje_type: SjeType,
}

impl Parse for SjeAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ident: Ident = input.parse()?;
        let sje_type = ident.to_string().parse()?;
        Ok(SjeAttribute { sje_type })
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SjeFieldAttribute {
    #[allow(dead_code)]
    /// value length
    pub len: Option<usize>,
    /// field name override
    pub name: Option<String>,
    /// json type name override
    pub ty: Option<String>,
    /// additional conversion method
    pub also_as: Option<String>,
    /// offset at which value begins
    pub offset: usize,
    pub decoder: bool,
}

impl Parse for SjeFieldAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut len = None;
        let mut name = None;
        let mut ty = None;
        let mut also_as = None;
        let mut offset = 0;
        let mut decoder = false;

        while !input.is_empty() {
            let lookahead = input.lookahead1();
            if lookahead.peek(Ident) {
                let ident: Ident = input.parse()?;
                if ident == "len" {
                    input.parse::<Token![=]>()?;
                    let len_lit: LitInt = input.parse()?;
                    len = Some(len_lit.base10_parse()?);
                } else if ident == "rename" {
                    input.parse::<Token![=]>()?;
                    let ref_lit: LitStr = input.parse()?;
                    name = Some(ref_lit.value());
                } else if ident == "ty" {
                    input.parse::<Token![=]>()?;
                    let ty_lit: LitStr = input.parse()?;
                    ty = Some(ty_lit.value());
                } else if ident == "also_as" {
                    input.parse::<Token![=]>()?;
                    let as_lit: LitStr = input.parse()?;
                    also_as = Some(as_lit.value());
                } else if ident == "offset" {
                    input.parse::<Token![=]>()?;
                    let offset_lit: LitInt = input.parse()?;
                    offset = offset_lit.base10_parse()?;
                } else if ident == "decoder" {
                    input.parse::<Token![=]>()?;
                    let decoder_lit: LitBool = input.parse()?;
                    decoder = decoder_lit.value();
                } else {
                    return Err(syn::Error::new_spanned(ident, "expected ['len' | 'rename' | 'ty']"));
                }
            } else {
                return Err(lookahead.error());
            }

            // Optional comma
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(SjeFieldAttribute {
            len,
            name,
            ty,
            also_as,
            offset,
            decoder,
        })
    }
}
