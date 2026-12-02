//! Derive macros for [`laravel-rust-enums`](https://docs.rs/laravel-rust-enums).
//!
//! Don't depend on this crate directly: the derives are re-exported by `laravel-rust-enums`, and
//! the code they generate refers to that crate as `::laravel_enums`.

#![warn(missing_docs)]

mod case;

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Data, DeriveInput, Fields, LitStr, parse_macro_input, spanned::Spanned};

use crate::case::RenameRule;

/// Implements `laravel_enums::Cases`, `Display`, `FromStr` and `AsRef<str>` for a fieldless
/// enum. Each variant's value is its serde name, so `#[serde(rename_all)]` and
/// `#[serde(rename)]` apply.
#[proc_macro_derive(Cases)]
pub fn derive_cases(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_cases(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `laravel_enums::Translatable`. Configure it with `#[enums(key = "...")]` to
/// override the translation key and `#[enums(namespace = "...")]` to read the enum's
/// translations from a namespace.
#[proc_macro_derive(Translatable, attributes(enums))]
pub fn derive_translatable(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_translatable(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

struct Variant {
    ident: syn::Ident,
    value: String,
}

fn variants(input: &DeriveInput, derive: &str) -> syn::Result<Vec<Variant>> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new(
            input.ident.span(),
            format!("`{derive}` can only be derived for enums"),
        ));
    };
    let rule = serde_rename_all(&input.attrs)?;

    data.variants
        .iter()
        .map(|variant| {
            if !matches!(variant.fields, Fields::Unit) {
                return Err(syn::Error::new(
                    variant.fields.span(),
                    format!("`{derive}` requires fieldless variants"),
                ));
            }
            let ident_name = variant.ident.to_string();
            let value = match serde_rename(&variant.attrs)? {
                Some(rename) => rename,
                None => rule.map_or_else(|| ident_name.clone(), |rule| rule.apply(&ident_name)),
            };
            Ok(Variant {
                ident: variant.ident.clone(),
                value,
            })
        })
        .collect()
}

fn expand_cases(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let variants = variants(input, "Cases")?;
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let idents: Vec<_> = variants.iter().map(|variant| &variant.ident).collect();
    let names: Vec<_> = idents.iter().map(ToString::to_string).collect();
    let values: Vec<_> = variants.iter().map(|variant| &variant.value).collect();

    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics ::laravel_enums::Cases for #ident #ty_generics #where_clause {
            const CASES: &'static [Self] = &[#(Self::#idents),*];

            fn name(&self) -> &'static str {
                match self { #(Self::#idents => #names),* }
            }

            fn value(&self) -> &'static str {
                match self { #(Self::#idents => #values),* }
            }
        }

        #[automatically_derived]
        impl #impl_generics ::core::fmt::Display for #ident #ty_generics #where_clause {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(::laravel_enums::Cases::value(self))
            }
        }

        #[automatically_derived]
        impl #impl_generics ::core::str::FromStr for #ident #ty_generics #where_clause {
            type Err = ::laravel_enums::UnknownCase;

            fn from_str(value: &str) -> ::core::result::Result<Self, Self::Err> {
                <Self as ::laravel_enums::Cases>::from_value(value)
                    .ok_or_else(|| ::laravel_enums::UnknownCase::new::<Self>(value))
            }
        }

        #[automatically_derived]
        impl #impl_generics ::core::convert::AsRef<str> for #ident #ty_generics #where_clause {
            fn as_ref(&self) -> &str {
                ::laravel_enums::Cases::value(self)
            }
        }
    })
}

fn expand_translatable(input: &DeriveInput) -> syn::Result<TokenStream2> {
    if !matches!(input.data, Data::Enum(_)) {
        return Err(syn::Error::new(
            input.ident.span(),
            "`Translatable` can only be derived for enums",
        ));
    }
    let options = EnumsOptions::parse(&input.attrs)?;
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let key = options.key.unwrap_or_else(|| case::trans_key(&ident.to_string()));
    let namespace = options.namespace.map_or_else(
        || quote!(::core::option::Option::None),
        |namespace| quote!(::core::option::Option::Some(#namespace)),
    );

    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics ::laravel_enums::Translatable for #ident #ty_generics #where_clause {
            const TRANS_KEY: &'static str = #key;
            const NAMESPACE: ::core::option::Option<&'static str> = #namespace;
        }
    })
}

#[derive(Default)]
struct EnumsOptions {
    key: Option<String>,
    namespace: Option<String>,
}

impl EnumsOptions {
    fn parse(attrs: &[syn::Attribute]) -> syn::Result<Self> {
        let mut options = Self::default();
        for attr in attrs.iter().filter(|attr| attr.path().is_ident("enums")) {
            attr.parse_nested_meta(|meta| {
                let target = if meta.path.is_ident("key") {
                    &mut options.key
                } else if meta.path.is_ident("namespace") {
                    &mut options.namespace
                } else {
                    return Err(meta.error("unknown `enums` option; expected `key` or `namespace`"));
                };
                let value: LitStr = meta.value()?.parse()?;
                if value.value().is_empty() {
                    return Err(syn::Error::new(value.span(), "the value can't be empty"));
                }
                *target = Some(value.value());
                Ok(())
            })?;
        }
        Ok(options)
    }
}

/// Reads `#[serde(rename_all = "...")]` or `#[serde(rename_all(serialize = "..."))]`.
fn serde_rename_all(attrs: &[syn::Attribute]) -> syn::Result<Option<RenameRule>> {
    let Some(lit) = serde_string(attrs, "rename_all")? else {
        return Ok(None);
    };
    RenameRule::parse(&lit.value())
        .map(Some)
        .ok_or_else(|| syn::Error::new(lit.span(), "unknown serde `rename_all` rule"))
}

/// Reads `#[serde(rename = "...")]` or `#[serde(rename(serialize = "..."))]`.
fn serde_rename(attrs: &[syn::Attribute]) -> syn::Result<Option<String>> {
    Ok(serde_string(attrs, "rename")?.map(|lit| lit.value()))
}

/// Finds a serde option's string value, preferring its `serialize` form, and skips every other
/// serde option.
fn serde_string(attrs: &[syn::Attribute], option: &str) -> syn::Result<Option<LitStr>> {
    let mut found = None;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
        attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident(option) {
                skip_meta(&meta)?;
                return Ok(());
            }
            if meta.input.peek(syn::Token![=]) {
                found = Some(meta.value()?.parse()?);
                return Ok(());
            }
            meta.parse_nested_meta(|inner| {
                if inner.path.is_ident("serialize") {
                    found = Some(inner.value()?.parse()?);
                } else {
                    skip_meta(&inner)?;
                }
                Ok(())
            })
        })?;
    }
    Ok(found)
}

/// Consumes a serde option this crate doesn't read, whatever its form.
fn skip_meta(meta: &syn::meta::ParseNestedMeta<'_>) -> syn::Result<()> {
    if meta.input.peek(syn::Token![=]) {
        meta.value()?.parse::<syn::Expr>()?;
    } else if meta.input.peek(syn::token::Paren) {
        meta.parse_nested_meta(|inner| skip_meta(&inner))?;
    }
    Ok(())
}
