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
