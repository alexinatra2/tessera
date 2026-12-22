use proc_macro2::TokenStream;
use quote::quote;

#[must_use]
pub fn backing(count: usize) -> TokenStream {
    match count {
        0..=8 => quote!(u8),
        9..=16 => quote!(u16),
        17..=32 => quote!(u32),
        33..=64 => quote!(u64),
        _ => quote!(u128),
    }
}

#[must_use]
pub fn bit(index: usize) -> u128 {
    let shift = u32::try_from(index).unwrap_or(127);
    1_u128.wrapping_shl(shift)
}

#[must_use]
pub fn all(count: usize) -> u128 {
    if count >= 128 {
        return u128::MAX;
    }
    let shift = u32::try_from(count).unwrap_or(127);
    1_u128.wrapping_shl(shift).wrapping_sub(1)
}
