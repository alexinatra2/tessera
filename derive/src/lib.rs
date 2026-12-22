use proc_macro::TokenStream;
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{parse_macro_input, Data, DeriveInput, Fields, Variant};

mod base;
mod bits;
mod mask;

type Variants<'a> = &'a Punctuated<Variant, Comma>;

#[proc_macro_derive(Variants)]
#[must_use]
pub fn derive_variants(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match enum_variants(&input) {
        Ok(variants) => base::expand(&input, variants).into(),
        Err(error) => error.to_compile_error().into(),
    }
}

#[proc_macro_derive(Mask)]
#[must_use]
pub fn derive_mask(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_mask(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

fn expand_mask(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let variants = enum_variants(input)?;
    if variants.len() > 128 {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "tessera masks support at most 128 variants",
        ));
    }
    Ok(mask::expand(input, variants))
}

fn enum_variants(input: &DeriveInput) -> syn::Result<Variants<'_>> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "tessera Variants requires a non-generic enum",
        ));
    }
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "tessera derives only apply to enums",
        ));
    };
    for variant in &data.variants {
        if !matches!(variant.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(
                variant,
                "tessera derives only support unit variants",
            ));
        }
    }
    Ok(&data.variants)
}
