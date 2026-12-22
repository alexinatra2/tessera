use tessera::{Mask, Variants};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Mask, Variants)]
enum Flag {
    A,
    B,
    C,
    D,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Mask, Variants)]
enum Medium {
    V0,
    V1,
    V2,
    V3,
    V4,
    V5,
    V6,
    V7,
    V8,
    V9,
    V10,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Mask, Variants)]
enum Wide {
    W0,
    W1,
    W2,
    W3,
    W4,
    W5,
    W6,
    W7,
    W8,
    W9,
    W10,
    W11,
    W12,
    W13,
    W14,
    W15,
    W16,
}

const FLAG_AB: FlagMask = FlagMask::EMPTY.with(Flag::A).with(Flag::B);
const FLAG_BC: FlagMask = FlagMask::bit(Flag::B).union(FlagMask::bit(Flag::C));
const FLAG_B: FlagMask = FLAG_AB.intersection(FLAG_BC);
const FLAG_A: FlagMask = FLAG_AB.difference(FLAG_BC);
const BLUE_FLAGS: FlagMask = {
    let mut mask = FlagMask::EMPTY;
    let mut index = 0;
    while index < Flag::COUNT {
        if let Some(variant) = Flag::from_index(index) {
            if matches!(variant, Flag::B | Flag::D) {
                mask = mask.with(variant);
            }
        }
        index = index.wrapping_add(1);
    }
    mask
};

#[test]
fn mask_width_tracks_variant_count() {
    assert_eq!(size_of::<FlagMask>(), size_of::<u8>());
    assert_eq!(size_of::<MediumMask>(), size_of::<u16>());
    assert_eq!(size_of::<WideMask>(), size_of::<u32>());
    assert_eq!(MediumMask::ALL.bits(), 0x07ff);
    assert_eq!(WideMask::ALL.bits(), 131_071);
    assert_eq!(Medium::ALL.len(), Medium::COUNT);
    assert_eq!(Wide::ALL.len(), Wide::COUNT);
}

#[test]
fn mask_operations_are_const() {
    assert_eq!(FLAG_AB, FlagMask::ALL.without(Flag::C).without(Flag::D));
    assert_eq!(FLAG_B, FlagMask::bit(Flag::B));
    assert_eq!(FLAG_A, FlagMask::bit(Flag::A));
    assert!(FLAG_AB.contains(Flag::A));
    assert!(!FLAG_AB.contains(Flag::C));
    assert_eq!(FLAG_AB.count(), 2);
    assert!(!FLAG_AB.is_empty());
    assert!(!FLAG_AB.is_all());
    assert!(FlagMask::ALL.is_all());
    assert_eq!(FlagMask::from_bits(0xff), FlagMask::ALL);
    assert_eq!(FlagMask::EMPTY.count(), 0);
    assert!(FlagMask::EMPTY.is_empty());
    assert_eq!(BLUE_FLAGS, FlagMask::bit(Flag::B).with(Flag::D));
}

#[test]
fn mask_index_checks_stay_in_range() {
    assert!(BLUE_FLAGS.contains_index(1));
    assert!(BLUE_FLAGS.contains_index(3));
    assert!(!BLUE_FLAGS.contains_index(0));
    assert!(!BLUE_FLAGS.contains_index(Flag::COUNT));
}

#[test]
fn mask_iteration_filters_variants() {
    let collected: Vec<_> = BLUE_FLAGS.iter().collect();
    assert_eq!(collected, vec![Flag::B, Flag::D]);

    let from = FlagMask::from_variants([Flag::C, Flag::A]);
    assert!(from.contains(Flag::A));
    assert!(from.contains(Flag::C));
    assert_eq!(from.count(), 2);
}
