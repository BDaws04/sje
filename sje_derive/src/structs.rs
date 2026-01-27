use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::spanned::Spanned;
use syn::{
    DataStruct,Fields, Ident, PathArguments, Type,
};

use crate::{
    SjeType, SjeAttribute, SjeFieldAttribute, resolve_type, JsonKind, type_to_ident
};

/// Entry point for handling structs based on SJE type
pub fn handle_struct(name: &syn::Ident, data_struct: DataStruct, sje_attr: SjeAttribute) -> TokenStream {
    match sje_attr.sje_type {
        SjeType::Object => handle_sje_object(name, data_struct, sje_attr),
        SjeType::Array => unimplemented!("array not supported"),
        SjeType::Tuple => unimplemented!("tuple not supported"),
        SjeType::Union => unimplemented!("union not supported"),
    }
}

/// Handle struct with SjeType::Object
fn handle_sje_object(name: &syn::Ident, data_struct: DataStruct, _sje_attr: SjeAttribute) -> TokenStream {
    let struct_name = Ident::new(&format!("{}Decoder", name), name.span());

    let fields = match data_struct.fields {
        Fields::Named(fields) => fields.named,
        _ => return quote! { compile_error!("Decoder can only be derived for structs with named fields."); }.into(),
    };

    let field_initializations = fields.iter().map(|field| {
        let field_name = field.ident.as_ref().unwrap();
        let mut key_len = field_name.to_string().len();
        let mut val_len = None;
        let mut ty_override = None;
        let skip_const = format_ident!("SKIP_{}", field_name.to_string().to_uppercase());
        if let Some(sje_attr) = field.attrs.iter().find(|attr| attr.path().is_ident("sje")) {
            let sje_field = sje_attr.parse_args::<SjeFieldAttribute>().expect("unable to parse");
            if let Some(name) = sje_field.name {
                key_len = name.len();
            }
            if let Some(len) = sje_field.len {
                val_len = Some(len);
            }
            if let Some(ty) = sje_field.ty {
                ty_override = Some(ty);
            }
            key_len += sje_field.offset;
        }

        match resolve_type(&field.ty, ty_override) {
            Ok(type_str) => {
                key_len += 4;
                match val_len {
                    Some(known_len) => {
                        let next = Ident::new(&format!("next_{}_with_known_len", type_str.as_str()), field_name.span());
                        let field_name_string = field_name.to_string();
                        quote! {
                            const #skip_const: usize = #key_len;
                            scanner.skip(#skip_const);
                            let (offset, len) = scanner.#next(#known_len).ok_or(sje::error::Error::MissingField(#field_name_string))?;
                            let #field_name = sje::LazyField::from_bytes(unsafe { bytes.get_unchecked(offset..offset + len) });
                        }
                    }
                    None => {
                        let next = Ident::new(&format!("next_{}", type_str.as_str()), field_name.span());
                        let field_name_string = field_name.to_string();
                        if type_str == JsonKind::Array {
                            quote! {
                                const #skip_const: usize = #key_len;
                                scanner.skip(#skip_const);
                                let (offset, len, count) = scanner.#next().ok_or(sje::error::Error::MissingField(#field_name_string))?;
                                let #field_name = (unsafe { bytes.get_unchecked(offset..offset + len) }, count);
                            }
                        } else {
                            quote! {
                                const #skip_const: usize = #key_len;
                                scanner.skip(#skip_const);
                                let (offset, len) = scanner.#next().ok_or(sje::error::Error::MissingField(#field_name_string))?;
                                let #field_name = sje::LazyField::from_bytes(unsafe { bytes.get_unchecked(offset..offset + len) });
                            }
                        }
                    }
                }
            }
            Err(e) => e.to_compile_error(),
        }
    });

    let field_assignments = fields.iter().map(|field| {
        let field_name = &field.ident;
        quote! {
            #field_name,
        }
    });

    let from_field_assignments = fields.iter().map(|field| {
        let field_name = &field.ident;
        quote! {
            #field_name: decoder.#field_name().into(),
        }
    });

    let from_impl = quote! {
        impl From<#struct_name<'_>> for #name {
            fn from(decoder: #struct_name<'_>) -> Self {
                Self {
                    #(#from_field_assignments)*
                }
            }
        }
    };

    let decode_impl = quote! {
        impl <'a> #struct_name<'a> {
            #[inline]
            pub fn decode(bytes: &'a [u8]) -> Result<Self, sje::error::Error> {
                let mut scanner = sje::scanner::JsonScanner::wrap(bytes);
                #(#field_initializations)*
                Ok(Self {
                    #(#field_assignments)*
                })
            }
        }
    };

    let accessor_methods = fields.iter().map(|field| {
        let field_name = &field.ident;
        let as_slice = Ident::new(&format!("{}_as_slice", field_name.as_ref().unwrap()), field_name.span());
        let as_str = Ident::new(&format!("{}_as_str", field_name.as_ref().unwrap()), field_name.span());

        let mut generated = quote! {};

        let field_type = &field.ty;
        if let syn::Type::Path(path) = field_type {
            if path.path.segments.last().map(|seg| seg.ident == "Vec").unwrap_or(false) {
                let array_count = Ident::new(&format!("{}_count", field_name.as_ref().unwrap()), field_name.span());
                generated.extend(quote! {
                    #[inline(always)]
                    pub const fn #as_slice(&self) -> &[u8] {
                        self.#field_name.0
                    }
                    #[inline(always)]
                    pub const fn #as_str(&self) -> &str {
                        unsafe { std::str::from_utf8_unchecked(self.#as_slice()) }
                    }
                    #[inline(always)]
                    pub const fn #array_count(&self) -> usize {
                        self.#field_name.1
                    }
                })
            } else {
                let as_lazy_field =
                    Ident::new(&format!("{}_as_lazy_field", field_name.as_ref().unwrap()), field_name.span());
                generated.extend(quote! {
                    #[inline(always)]
                    pub const fn #as_slice(&self) -> &[u8] {
                        self.#field_name.as_slice()
                    }
                    #[inline(always)]
                    pub const fn #as_str(&self) -> &str {
                        self.#field_name.as_str()
                    }
                    #[inline(always)]
                    pub const fn #as_lazy_field(&self) -> &sje::LazyField<'a, #field_type> {
                        &self.#field_name
                    }
                })
            }
        }

        if let Some(sje_attr) = field.attrs.iter().find(|attr| attr.path().is_ident("sje")) {
            let sje_field = sje_attr.parse_args::<SjeFieldAttribute>().expect("unable to parse");
            if let Some(also_as) = sje_field.also_as {
                let type_name = also_as.split("::").last().map(|s| s.to_string()).unwrap();
                let type_name_ident: syn::Path = syn::parse_str(&also_as).unwrap();
                let also_as = Ident::new(
                    &format!("{}_as_{}", field_name.as_ref().unwrap(), type_name.to_snake_case()),
                    field_name.span(),
                );
                generated.extend(quote! {

                    #[inline]
                    pub fn #also_as(&self) -> #type_name_ident {
                        self.#as_str().parse().unwrap()
                    }
                });
            }
        }

        generated
    });

    let new_fields = fields.iter().map(|field| {
        let field_name = &field.ident;
        let field_type = &field.ty;
        if let syn::Type::Path(path) = field_type {
            if path.path.segments.last().map(|seg| seg.ident == "Vec").unwrap_or(false) {
                quote! {
                    #field_name: (&'a [u8], usize),
                }
            } else {
                quote! {
                    #field_name: sje::LazyField<'a, #field_type>,
                }
            }
        } else {
            quote! {}
        }
    });

    let iterators = fields.iter().map(|field| {
        let mut decoder = false;
        if let Some(sje_attr) = field.attrs.iter().find(|attr| attr.path().is_ident("sje")) {
            let sje_field = sje_attr.parse_args::<SjeFieldAttribute>().expect("unable to parse");
            decoder = sje_field.decoder
        }

        let field_name = &field.ident;
        let field_type = &field.ty;

        if let syn::Type::Path(path) = field_type {
            if path.path.segments.last().map(|seg| seg.ident == "Vec").unwrap_or(false) {
                if let Some(segment) = path.path.segments.last() {
                    if let PathArguments::AngleBracketed(args) = &segment.arguments {
                        if let Some(syn::GenericArgument::Type(arg_type)) = args.args.first() {
                            let array_struct_name =
                                format_ident!("{}", field_name.as_ref().unwrap().to_string().to_upper_camel_case());
                            let array_fn_name = format_ident!("{}", field_name.as_ref().unwrap().to_string());
                            let iterator_name =
                                format_ident!("{}Iter", field_name.as_ref().unwrap().to_string().to_upper_camel_case());
                            let next_impl = iterator_next_impl(arg_type, decoder);

                            let mut code = quote! {
                                #[derive(Debug)]
                                pub struct #array_struct_name<'a> {
                                    bytes: &'a [u8],
                                    remaining: usize,
                                }

                                impl #struct_name<'_> {
                                    #[inline]
                                    pub const fn #array_fn_name(&self) -> #array_struct_name {
                                        #array_struct_name { bytes: self.#array_fn_name.0, remaining: self.#array_fn_name.1 }
                                    }
                                }
                                pub struct #iterator_name<'a> {
                                    scanner: sje::scanner::JsonScanner<'a>,
                                    remaining: usize,
                                }
                                impl ExactSizeIterator for #iterator_name<'_> {

                                    #[inline(always)]
                                    fn len(&self) -> usize {
                                        self.remaining
                                    }
                                }
                            };

                            if decoder {
                                let arg_type_decoder = format_ident!("{}Decoder", type_to_ident(arg_type).unwrap());
                                code.extend(quote! {
                                    impl <'a> From<#array_struct_name<'a>> for Vec<#arg_type_decoder<'a>> {
                                        fn from(value: #array_struct_name<'a>) -> Self {
                                            value.into_iter().collect()
                                        }
                                    }

                                    impl<'a> IntoIterator for #array_struct_name<'a> {
                                        type Item = #arg_type_decoder<'a>;
                                        type IntoIter = #iterator_name<'a>;
                                        fn into_iter(self) -> Self::IntoIter {
                                            #iterator_name {
                                                scanner: sje::scanner::JsonScanner::wrap(self.bytes),
                                                remaining: self.remaining
                                            }
                                        }
                                    }
                                    impl <'a> Iterator for #iterator_name<'a> {
                                        type Item = #arg_type_decoder<'a>;
                                        #[inline]
                                        fn next(&mut self) -> Option<Self::Item> {
                                            #next_impl
                                        }
                                        #[inline]
                                        fn size_hint(&self) -> (usize, Option<usize>) {
                                            (self.remaining, Some(self.remaining))
                                        }
                                    }
                                    impl From<#array_struct_name<'_>> for Vec<#arg_type> {
                                        fn from(value: #array_struct_name<'_>) -> Self {
                                            value.into_iter().map(|decoder| decoder.into()).collect()
                                        }
                                    }
                                });
                            } else {
                                code.extend(quote! {
                                    impl From<#array_struct_name<'_>> for Vec<#arg_type> {
                                        fn from(value: #array_struct_name) -> Self {
                                            value.into_iter().collect()
                                        }
                                    }

                                    impl<'a> IntoIterator for #array_struct_name<'a> {
                                        type Item = #arg_type;
                                        type IntoIter = #iterator_name<'a>;

                                        fn into_iter(self) -> Self::IntoIter {
                                            #iterator_name {
                                                scanner: sje::scanner::JsonScanner::wrap(self.bytes),
                                                remaining: self.remaining
                                            }
                                        }
                                    }

                                    impl Iterator for #iterator_name<'_> {
                                        type Item = #arg_type;

                                        #[inline]
                                        fn next(&mut self) -> Option<Self::Item> {
                                            #next_impl
                                        }
                                        #[inline]
                                        fn size_hint(&self) -> (usize, Option<usize>) {
                                            (self.remaining, Some(self.remaining))
                                        }
                                    }
                                });
                            }
                            return code;
                        }
                    }
                }
            } else {
                return quote! {
                    impl #struct_name<'_> {
                        #[inline]
                        pub fn #field_name(&self) -> #field_type {
                            self.#field_name.get().unwrap()
                        }
                    }
                };
            }
        }
        quote! {}
    });

    let generated = quote! {
        #[derive(Debug)]
        pub struct #struct_name<'a> {
            #(#new_fields)*
        }

        #from_impl

        #decode_impl

        impl <'a> #struct_name<'a> {
            #(#accessor_methods)*
        }

        #(#iterators)*
    };

    generated.into()
}

fn iterator_next_impl(ty: &Type, decoder: bool) -> proc_macro2::TokenStream {
    match ty {
        Type::Path(path) => {
            let mut code = quote! {};
            let mut p = path.path.clone();
            if let Some(last) = p.segments.last_mut() {
                // last.ident = format_ident!("{}Decoder", last.ident);
                let ident = match decoder {
                    true => format_ident!("{}Decoder", last.ident.clone()),
                    false => format_ident!("{}", last.ident.clone()),
                };

                let last = match decoder {
                    true => quote! {
                        Some(#ident::decode(bytes).unwrap())
                    },
                    false => quote! {
                        let s = unsafe { std::str::from_utf8_unchecked(bytes) };
                        Some(#ident::from_str(s).unwrap())
                    },
                };

                code.extend(quote! {
                    if self.scanner.position() + 1 == self.scanner.bytes().len() {
                        return None;
                    }
                    self.scanner.skip(1);
                    let (offset, len) = self.scanner.next_object()?;
                    self.remaining -= 1;

                    let bytes = &self.scanner.bytes()[offset..offset + len];
                    let bytes = unsafe { std::slice::from_raw_parts(bytes.as_ptr(), bytes.len()) };
                    #last
                    // Some(#ident::decode(bytes).unwrap())
                });
            }
            code
        }
        Type::Tuple(tuple) => {
            // Generate code for processing each element
            let mut code = quote! {};
            let mut tuple_values = Vec::new();

            code.extend(quote! {
                if self.scanner.position() + 1 == self.scanner.bytes().len() {
                    return None;
                }
                self.scanner.skip(1);
                let (offset, len) = self.scanner.next_tuple()?;
                let mut tuple_scanner = unsafe { sje::scanner::JsonScanner::wrap(self.scanner.bytes().get_unchecked(offset..offset + len)) };
            });

            // Iterate over the tuple elements and generate code for each element
            for (i, _) in tuple.elems.iter().enumerate() {
                // Dynamically generate a variable name based on the index
                let var_name = format_ident!("val_{i}");

                // Generate the code for processing this element
                code.extend(quote! {
                    tuple_scanner.skip(1);
                    let (offset, len) = tuple_scanner.next_string()?;
                    let str = unsafe { std::str::from_utf8_unchecked(tuple_scanner.bytes().get_unchecked(offset..offset + len)) };
                    let #var_name = str.parse().unwrap();
                });

                // Add the variable to the tuple values vector for dynamic construction
                tuple_values.push(quote! { #var_name });
            }

            // Combine the generated code and the `Some(...)` expression
            code.extend(quote! {
                self.remaining -= 1;
                Some((#(#tuple_values),*))
            });

            code
        }
        _ => {
            // If it's not a tuple, return an empty TokenStream
            quote! {}
        }
    }
}