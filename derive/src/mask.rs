use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};
use syn::{DeriveInput, Ident, Visibility};

use crate::{bits, Variants};

struct Layout<'a> {
    ident: &'a Ident,
    vis: &'a Visibility,
    mask: Ident,
    backing: TokenStream,
    all_bits: Literal,
    count: Literal,
    indices: Vec<Literal>,
    names: Vec<&'a Ident>,
    bit_literals: Vec<Literal>,
}

impl<'a> Layout<'a> {
    fn from_input(input: &'a DeriveInput, variants: Variants<'a>) -> Self {
        let count = variants.len();
        let ident = &input.ident;
        let indices: Vec<_> = (0..count).map(Literal::usize_unsuffixed).collect();
        let bit_literals = (0..count)
            .map(|index| Literal::u128_unsuffixed(bits::bit(index)))
            .collect();
        Self {
            ident,
            vis: &input.vis,
            mask: format_ident!("{ident}Mask"),
            backing: bits::backing(count),
            all_bits: Literal::u128_unsuffixed(bits::all(count)),
            count: Literal::usize_unsuffixed(count),
            indices,
            names: variants.iter().map(|variant| &variant.ident).collect(),
            bit_literals,
        }
    }
}

#[must_use]
pub fn expand(input: &DeriveInput, variants: Variants<'_>) -> TokenStream {
    let layout = Layout::from_input(input, variants);
    let mask = &layout.mask;
    let head = head(&layout);
    let consts = consts(&layout);
    let bit = bit_method(&layout);
    let values = value_methods(&layout);
    let membership = membership(&layout);
    let sets = set_methods(&layout);
    let runtime = runtime_methods(&layout);
    quote! {
        #head
        impl #mask {
            #consts
            #bit
            #values
            #membership
            #sets
            #runtime
        }
    }
}

fn head(layout: &Layout<'_>) -> TokenStream {
    let mask = &layout.mask;
    let vis = layout.vis;
    let backing = &layout.backing;
    quote! {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(transparent)]
        #vis struct #mask(::tessera::RawMask<#backing>);
    }
}

fn consts(layout: &Layout<'_>) -> TokenStream {
    let vis = layout.vis;
    let backing = &layout.backing;
    let all_bits = &layout.all_bits;
    quote! {
        #vis const EMPTY: Self =
            Self(::tessera::RawMask::<#backing>::from_bits(0));
        #vis const ALL: Self =
            Self(::tessera::RawMask::<#backing>::from_bits(#all_bits));
    }
}

fn bit_method(layout: &Layout<'_>) -> TokenStream {
    let vis = layout.vis;
    let ident = layout.ident;
    let backing = &layout.backing;
    let names = &layout.names;
    let values = &layout.bit_literals;
    quote! {
        #[must_use]
        #vis const fn bit(variant: #ident) -> Self {
            let bits: #backing = match variant {
                #(#ident::#names => #values),*
            };
            Self(::tessera::RawMask::<#backing>::from_bits(bits))
        }
    }
}

fn value_methods(layout: &Layout<'_>) -> TokenStream {
    let vis = layout.vis;
    let backing = &layout.backing;
    let all_bits = &layout.all_bits;
    quote! {
        #[must_use]
        #vis const fn from_bits(bits: #backing) -> Self {
            Self(::tessera::RawMask::<#backing>::from_bits(bits & #all_bits))
        }

        #[must_use]
        #vis const fn bits(self) -> #backing {
            self.0.bits()
        }

        #[must_use]
        #vis const fn is_empty(self) -> bool {
            self.0.is_empty()
        }

        #[must_use]
        #vis const fn is_all(self) -> bool {
            self.bits() == #all_bits
        }

        #[must_use]
        #vis const fn count(self) -> u32 {
            self.0.count()
        }
    }
}

fn membership(layout: &Layout<'_>) -> TokenStream {
    let vis = layout.vis;
    let ident = layout.ident;
    let count = &layout.count;
    quote! {
        #[must_use]
        #vis const fn contains(self, variant: #ident) -> bool {
            self.0.contains_bits(Self::bit(variant).0)
        }

        #[must_use]
        #vis const fn contains_index(self, index: usize) -> bool {
            if index >= #count {
                return false;
            }
            self.0.test_index(index)
        }
    }
}

fn set_methods(layout: &Layout<'_>) -> TokenStream {
    let vis = layout.vis;
    let ident = layout.ident;
    quote! {
        #[must_use]
        #vis const fn with(self, variant: #ident) -> Self {
            Self(self.0.union(Self::bit(variant).0))
        }

        #[must_use]
        #vis const fn without(self, variant: #ident) -> Self {
            Self(self.0.without_bits(Self::bit(variant).0))
        }

        #[must_use]
        #vis const fn union(self, other: Self) -> Self {
            Self(self.0.union(other.0))
        }

        #[must_use]
        #vis const fn intersection(self, other: Self) -> Self {
            Self(self.0.intersection(other.0))
        }

        #[must_use]
        #vis const fn difference(self, other: Self) -> Self {
            Self(self.0.without_bits(other.0))
        }
    }
}

fn runtime_methods(layout: &Layout<'_>) -> TokenStream {
    let vis = layout.vis;
    let ident = layout.ident;
    let count = &layout.count;
    let indices = &layout.indices;
    let names = &layout.names;
    quote! {
        #[must_use]
        #vis fn from_variants(
            variants: impl ::core::iter::IntoIterator<Item = #ident>,
        ) -> Self {
            variants
                .into_iter()
                .fold(Self::EMPTY, |mask, variant| mask.with(variant))
        }

        #[must_use]
        #vis fn iter(self) -> impl ::core::iter::Iterator<Item = #ident> {
            (0_usize..#count).filter_map(move |index| {
                if self.contains_index(index) {
                    match index {
                        #(#indices => ::core::option::Option::Some(#ident::#names)),*,
                        _ => ::core::option::Option::None,
                    }
                } else {
                    ::core::option::Option::None
                }
            })
        }
    }
}
