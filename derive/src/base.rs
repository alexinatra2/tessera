use proc_macro2::{Literal, TokenStream};
use quote::quote;
use syn::DeriveInput;

use crate::Variants;

#[must_use]
pub fn expand(input: &DeriveInput, variants: Variants<'_>) -> TokenStream {
    let ident = &input.ident;
    let vis = &input.vis;
    let count = variants.len();
    let names: Vec<_> = variants.iter().map(|variant| &variant.ident).collect();
    let indices: Vec<_> = (0..count).map(Literal::usize_unsuffixed).collect();
    let count_literal = Literal::usize_unsuffixed(count);
    quote! {
        impl #ident {
            #vis const COUNT: usize = #count_literal;
            #vis const ALL: [Self; #count_literal] = [#(Self::#names),*];

            #[must_use]
            #vis const fn index(self) -> usize {
                match self {
                    #(Self::#names => #indices),*
                }
            }

            #[must_use]
            #vis const fn from_index(index: usize) -> ::core::option::Option<Self> {
                match index {
                    #(#indices => ::core::option::Option::Some(Self::#names)),*,
                    _ => ::core::option::Option::None,
                }
            }
        }
    }
}
