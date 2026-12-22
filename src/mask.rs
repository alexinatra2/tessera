use crate::convert::usize_to_u32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[doc(hidden)]
pub struct RawMask<T> {
    bits: T,
}

macro_rules! impl_raw_mask {
    ($($ty:ty => $width:literal),+ $(,)?) => {
        $(
            impl RawMask<$ty> {
                #[must_use]
                pub const fn from_bits(bits: $ty) -> Self {
                    Self { bits }
                }

                #[must_use]
                pub const fn bits(self) -> $ty {
                    self.bits
                }

                #[must_use]
                pub const fn is_empty(self) -> bool {
                    self.bits == 0
                }

                #[must_use]
                pub const fn contains_bits(self, bits: Self) -> bool {
                    self.bits & bits.bits != 0
                }

                #[must_use]
                pub const fn union(self, other: Self) -> Self {
                    Self {
                        bits: self.bits | other.bits,
                    }
                }

                #[must_use]
                pub const fn intersection(self, other: Self) -> Self {
                    Self {
                        bits: self.bits & other.bits,
                    }
                }

                #[must_use]
                pub const fn without_bits(self, bits: Self) -> Self {
                    Self {
                        bits: self.bits & !bits.bits,
                    }
                }

                #[must_use]
                pub const fn count(self) -> u32 {
                    self.bits.count_ones()
                }

                #[must_use]
                pub const fn test_index(self, index: usize) -> bool {
                    if index >= $width {
                        return false;
                    }
                    let bit: $ty = 1;
                    self.bits & bit.wrapping_shl(usize_to_u32(index)) != 0
                }
            }
        )+
    };
}

impl_raw_mask!(u8 => 8, u16 => 16, u32 => 32, u64 => 64, u128 => 128);
