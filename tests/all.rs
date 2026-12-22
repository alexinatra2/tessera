use tessera::{Mask, Variants};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Variants)]
enum Color {
    Red,
    Green,
    Blue,
}

const RED_INDEX: usize = Color::Red.index();
const RED: Option<Color> = Color::from_index(RED_INDEX);

#[test]
fn all_lists_variants_in_order() {
    assert_eq!(Color::COUNT, 3);
    assert_eq!(Color::ALL, [Color::Red, Color::Green, Color::Blue]);
    assert_eq!(Color::ALL.iter().copied().count(), Color::COUNT);
}

#[test]
fn index_round_trips() {
    for (index, variant) in Color::ALL.into_iter().enumerate() {
        assert_eq!(variant.index(), index);
        assert_eq!(Color::from_index(index), Some(variant));
    }
    assert_eq!(Color::from_index(Color::COUNT), None);
}

#[test]
fn index_helpers_are_const() {
    assert_eq!(RED, Some(Color::Red));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Mask)]
enum Direction {
    North,
    East,
    South,
    West,
}

#[test]
fn mask_derives_independently() {
    let diagonal = DirectionMask::bit(Direction::North).with(Direction::East);
    assert_eq!(diagonal.count(), 2);
    assert!(diagonal.contains(Direction::North));
    assert!(diagonal.contains(Direction::East));
    assert!(!diagonal.contains(Direction::South));
    assert!(!diagonal.contains(Direction::West));
}
