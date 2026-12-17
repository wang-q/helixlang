use helixlang::{Item, compile};
#[test]
fn instances_are_groups() {
    let f=compile("pic dot { circle (0,0) r=3 fill=warm; } usepic dot at=(10,0) name=a; group {usepic dot at=(30,0) name=b;} line (a) (b);").unwrap();
    assert_eq!(f.items.len(), 3);
    assert!(matches!(f.items[1],Item::Circle{center,..} if center.x==30.));
}
#[test]
fn bad_instances_fail() {
    for s in [
        "usepic nope;",
        "pic a {usepic a;}",
        "pic a {} pic a {}",
        "pic a {} usepic a bogus;",
        "group { pic a {} }",
    ] {
        assert!(compile(s).is_err(), "{s}");
    }
}

#[test]
fn library_marks_resolve_coordinates_without_global_state() {
    use helixlang::{Font, Library, Vars, ast::Coord};
    let mut lib = Library::default();
    lib.register_pic("dot", "circle (0,0) r=4 fill=accent;")
        .unwrap();
    lib.register_coordinate(
        "middle",
        Coord::OnPath {
            name: "track".into(),
            t: 0.5,
        },
    )
    .unwrap();
    let src = "line (0,0) (80,0) name=track; usepic dot at=(middle) name=m;";
    let f = lib.compile(src, &Vars::new(), Font::builtin()).unwrap();
    assert!(matches!(f.items[1],Item::Circle{center,..} if center.x==40.));
    assert!(compile(src).is_err());
    assert!(lib.register_pic("dot", "").is_err());
    assert!(lib.register_pic("a;", "").is_err());
    assert!(
        lib.register_coordinate("middle", Coord::Abs(0., 0.))
            .is_err()
    );
    assert!(
        lib.compile("pic dot {} usepic dot;", &Vars::new(), Font::builtin())
            .is_err()
    );
}

#[test]
fn sloped_marks_follow_the_world_tangent_once() {
    let f = compile(
        "pic tip { circle (4,0) r=1; }
line (80,0) (0,0) name=track;
usepic tip at=(track,0.5) sloped;
group rotate=90 scale=-2 {
  usepic tip at=(track,0.5) sloped upsidedown;
}
group at=(track,0.5) sloped upsidedown { circle (4,0) r=1; }",
    )
    .unwrap();
    assert_eq!(f.items.len(), 4);
    for (item, x) in f.items[1..].iter().zip([44., 32., 36.]) {
        assert!(matches!(item,Item::Circle{center,..} if center.x==x && center.y==0.));
    }
}

#[test]
fn repeated_marks_turn_on_a_curve() {
    let f = compile(
        "pic tip { circle (4,0) r=1; }
curve (0,0) (0,80) (80,80) (80,0) name=track;
each $t in (0,0.5,1) {
  usepic tip at=(track,$t) sloped upsidedown;
}",
    )
    .unwrap();
    assert_eq!(f.items.len(), 4);
    for (item, (x, y)) in f.items[1..].iter().zip([(0., 4.), (44., 60.), (80., -4.)]) {
        assert!(
            matches!(item,Item::Circle{center,..} if (center.x-x).abs()<0.01 && (center.y-y).abs()<0.01),
            "{item:?}"
        );
    }
}

#[test]
fn sloped_marks_require_a_path_and_one_rotation() {
    for keys in [
        "sloped",
        "at=(1,2) sloped",
        "upsidedown",
        "at=(track,0.5) sloped rotate=20",
    ] {
        let src = format!(
            "pic tip {{ circle (4,0) r=1; }} line (0,0) (10,0) name=track; usepic tip {keys};"
        );
        assert!(compile(&src).is_err(), "{keys}");
    }
}

#[test]
fn forward_reference_uses_the_styled_tangent() {
    let f = compile(
        "style follow=at=(track,0.5) sloped upsidedown;
circle (tip) r=1;
group style=follow { point (4,0) name=tip; }
line (0,0) (0,80) name=track;",
    )
    .unwrap();
    assert!(
        matches!(f.items[0],Item::Circle{center,..} if center.x==0. && center.y==44.)
    );
}
