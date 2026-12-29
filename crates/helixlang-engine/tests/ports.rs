//! Private graphic names, exported places and registered picture instances.
use helixlang_engine::{Font, Item, Library, P, Vars, compile};

#[test]
fn repeated_graphics_publish_only_the_selected_places() {
    let f = compile(
        "
        group([line('body','out',name='wire'),circle([0,0],8,name='body'),
               point([12,0],'out')],ports=['out']) as @unit;
        draw @unit | with(at=[20,20],name='a');
        draw @unit | with(at=[80,20],rotate=180,name='b');
        draw line('a.out','b.out',name='bridge');
        draw point(on_path('bridge',0.5),'middle');
    ",
    )
    .unwrap();
    assert_eq!(f.names.len(), 5);
    assert_eq!(f.names["a.out"].at(), P::new(32., 20.));
    assert_eq!(f.names["b.out"].at(), P::new(68., 20.));
    assert_eq!(f.names["middle"].at(), P::new(50., 20.));
    let Item::Line { pts, .. } = &f.items[0] else {
        unreachable!()
    };
    assert_eq!(pts, &[P::new(28., 20.), P::new(32., 20.)]);
}

#[test]
fn a_nested_shape_port_keeps_its_frame_and_can_be_reexported() {
    let f = compile(
        "
        draw point([99,99],'p');
        draw group(name='router',ports=['unit.p'],at=[10,4]) {
            draw group(name='unit',ports=['p'],rotate=90,scale=2) {
                draw rect([2,0],size=[6,4],name='p');
            }
        }
        draw point(anchor('router.unit.p','east'),'tip');
    ",
    )
    .unwrap();
    assert_eq!(f.names["p"].at(), P::new(99., 99.));
    assert_eq!(f.names["tip"].at(), P::new(10., 14.));
    assert!(!f.names.contains_key("unit.p"));
    assert!(!f.names.contains_key("unit"));
}

#[test]
fn private_paths_regions_and_current_bounds_are_local_to_each_call() {
    let f = compile(
        "
        draw circle([500,0],10);
        options(ports=[]) as @local;
        each [0,40] as @x {
            draw group(at=[@x,0],style=@local) {
                draw line([0,0],[10,0],name='s');
                draw circle(on_path('s',0.5),1,name='c');
                draw paths(name='region') {draw rect([0,0],[10,10]);}
                draw group(clip='region') {draw circle('c',10);}
                draw point(anchor('ink','east'),'edge',dot=true);
            }
        }
    ",
    )
    .unwrap();
    assert!(f.names.is_empty());
    let points = f
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Point { pos, .. } => Some(pos.x),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(points, vec![10.5, 50.5]);
}

#[test]
fn usepic_ports_preserve_the_definition_and_call_site() {
    let mut lib = Library::default();
    lib.register_pic("jack", "draw point([0,0],'p');\ndraw circle('p',4);")
        .unwrap();
    let src = "draw usepic('jack',name='a',ports=['p']);
        draw usepic('jack',name='b',at=[40,0],ports=['p']);";
    let map = lib
        .compile_with_source_map(src, &Vars::new(), Font::builtin())
        .unwrap();
    assert_eq!(map.origins().len(), 2);
    assert_eq!(map.origins()[1].line, 2);
    assert_eq!(map.origins()[1].usepic.unwrap().line, 2);
    assert_eq!(map.figure().names["b.p"].at(), P::new(40., 0.));
}

#[test]
fn invalid_ports_fail_on_the_declaration_or_reference() {
    for (src, part) in [
        ("draw group(ports='p') {draw circle([0,0],1);}", "ports"),
        ("draw group(ports=[3]) {draw circle([0,0],1);}", "ports"),
        ("draw group(ports=['']) {draw circle([0,0],1);}", "ports"),
        ("draw group(ports=['ink']) {draw circle([0,0],1);}", "ink"),
        (
            "draw group(ports=['p','p'],name='a') {draw circle([0,0],1,name='p');}",
            "p",
        ),
        (
            "draw group(ports=['p']) {draw circle([0,0],1,name='p');}",
            "name",
        ),
        (
            "draw group(ports=['p'],name='a') {draw line([0,0],[10,0],name='p');}",
            "p",
        ),
        (
            "draw group(ports=['p'],name='a') {draw circle([0,0],1,name='p');} draw point([0,0],'a.p');",
            "already taken",
        ),
        (
            "draw group(ports=[]) {draw point([0,0],'p');draw point([1,1],'p');}",
            "already taken",
        ),
        (
            "draw group(ports=[]) {draw circle([0,0],1,name='p');} draw circle('p',1);",
            "No point",
        ),
        (
            "draw circle('a.p',1); draw group(ports=['p'],name='a') {draw circle([0,0],1,name='p');}",
            "No point",
        ),
        (
            "draw point([1,1],'p'); draw group(ports=[]) {draw circle('p',1);}",
            "No point",
        ),
        (
            "draw group(ports=[]) {draw line([0,0],[1,0],name='s');} draw circle(on_path('s',0.5),1);",
            "s",
        ),
    ] {
        let ds = compile(src).expect_err(src);
        assert!(ds.iter().any(|d| d.msg.contains(part)), "{src}: {ds:?}");
    }
}

#[test]
fn deep_private_groups_resolve_their_own_forward_references() {
    // Each level needs the next group's measured east edge. Repeating every
    // child's name probes on every parent pass takes exponential time.
    let mut body = "draw group(name='g',ports=[]) { draw circle([0,0],2); }".to_owned();
    for _ in 0..13 {
        body = format!(
            "draw group(name='g',ports=[]) {{
            draw circle('p',1);
            {body}
            draw point(anchor('g','east'),'p');
        }}"
        );
    }
    let f = compile(&body).unwrap();
    assert_eq!(f.items.len(), 14);
    assert_eq!(f.names.len(), 1);
    assert_eq!(f.size().0, 5. + 13. * 1.5);
}

#[test]
fn a_probe_cannot_reuse_positions_from_a_different_frame_or_cell() {
    let f = compile(
        "
        draw group(ports=['last'],name='outer',at='target',rotate=90) {
            draw group(name='inner') {draw circle([2,0],3);}
            draw point(anchor('inner','north'),'last');
        }
        draw group(name='origin') {draw circle([60,10],4);}
        draw point(anchor('origin','east'),'target');
        draw point('outer.last','p');
    ",
    )
    .unwrap();
    assert_eq!(f.names["p"].at(), P::new(64.5, 15.5));
}

#[test]
fn ticks_reuse_a_private_named_path_at_each_step() {
    let f = compile(
        "draw line([0,0],[80,0],name='axis');
        draw group(at=on_path('axis',0),sloped=true,step=40,ports=[]) {
            draw point([0,0],'p');
            draw line('p',[0,6],name='tick');
            draw circle(on_path('tick',1),2,name='head');
        }",
    )
    .unwrap();
    assert!(f.names.is_empty());
    assert_eq!(f.items.len(), 7);
    for i in 0..3 {
        assert!(matches!(f.items[2*i+2], Item::Circle { center, .. }
            if center == P::new(40. * i as f32, 6.)));
    }
}
