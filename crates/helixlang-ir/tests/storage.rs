use helixlang_ir::{Arrow, Heads, Item, Style, Tip};

#[test]
fn plain_items_do_not_reserve_eight_arrow_tips() {
    assert!(size_of::<Heads>() < size_of::<Tip>());
    assert!(size_of::<Style>() <= 256);
    assert!(size_of::<Item>() <= 320);
}

#[test]
fn editing_a_cloned_stack_preserves_the_original() {
    let mut original = Heads::NONE;
    original.end[0] = Tip::head(2.);
    original.nend = 1;
    let mut other = original.clone();
    assert!(std::ptr::eq(original.at(Arrow::End), other.at(Arrow::End)));
    other.end[0].length += 5.;
    assert_eq!(original.end[0], Tip::head(2.));
    assert_ne!(other.end[0], original.end[0]);
}

#[test]
fn explicit_empty_storage_has_the_same_value_as_an_unused_end() {
    let mut heads = Heads::NONE;
    heads.start = [Tip::SPACE; helixlang_ir::MAX_TIPS].into();
    assert_eq!(heads, Heads::NONE);
    heads.end[0] = Tip::head(3.);
    heads.nend = 1;
    let mut copy = heads.clone();
    copy.start[0] = Tip::head(1.);
    assert!(std::ptr::eq(heads.at(Arrow::End), copy.at(Arrow::End)));
    assert_eq!(heads.start[0], Tip::SPACE);
}
