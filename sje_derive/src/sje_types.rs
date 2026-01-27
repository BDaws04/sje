use crate::Error;
use proc_macro2::Span;
use syn::{Ident, PathSegment, Type, TypePath};

// Json type mapping + Type resolution

#[derive(PartialEq, Eq, Clone, Debug)]
pub enum JsonKind {
    Number,
    String,
    Boolean,
    Array,
    Object,
}
impl JsonKind {
    #[inline(always)]
    pub const fn as_str(&self) -> &'static str {
        match self {
            JsonKind::Number => "number",
            JsonKind::String => "string",
            JsonKind::Boolean => "boolean",
            JsonKind::Array => "array",
            JsonKind::Object => "object",
        }
    }
}

pub fn resolve_type(ty: &Type, ty_override: Option<String>) -> syn::Result<JsonKind> {
    if let Some(ty_override) = ty_override {
        return match ty_override.as_str() {
            "number" => Ok(JsonKind::Number),
            "string" => Ok(JsonKind::String),
            "boolean" => Ok(JsonKind::Boolean),
            "array" => Ok(JsonKind::Array),
            "object" => Ok(JsonKind::Object),
            _ => Err(Error::new(Span::call_site(), format!("unknown ty override `{}`", ty_override))),
        };
    }

    match ty {
        Type::Path(type_path) => {
            let ident = type_path.path.segments.last().unwrap().ident.to_string();

            match ident.as_str() {
                // Primitive number types
                "u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128" | "f32" | "f64" => {
                    Ok(JsonKind::Number)
                }
                "String" => Ok(JsonKind::String),
                "bool" => Ok(JsonKind::Boolean),
                "Vec" => Ok(JsonKind::Array),
                _ => Err(Error::new(Span::call_site(), "Only primitives, String, and Vec are allowed")),
            }
        }
        _ => Err(Error::new(Span::call_site(), "Unsupported type: Only primitives, String, and Vec<u8> are allowed")),
    }
}

#[allow(dead_code)]
pub fn is_integer_type(ty: &Type) -> bool {
    if let Type::Path(type_path) = ty {
        if let Some(PathSegment { ident, .. }) = type_path.path.segments.last() {
            return matches!(
                ident.to_string().as_str(),
                "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize"
            );
        }
    }
    false
}

/// Try to extract the bare `Ident` from a `&Type::Path`.
pub fn type_to_ident(ty: &Type) -> Option<Ident> {
    if let Type::Path(TypePath { qself: None, path }) = ty {
        // if it's something like `Foo` or `my::crate::Bar`,
        // `.segments.last()` is the `Bar` segment
        path.segments.last().map(|seg| seg.ident.clone())
    } else {
        None
    }
}
