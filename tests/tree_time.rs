use helixlang::{Item, compile, pdf, svg};

#[test]
fn elapsed_time_axis_and_branch_annotations() {
    let f=compile(r#"draw tree([20,100],"((A:2,B:2)X:2,C:4);") | mode('chronogram') | depth(200) | gap(40) | size(12) | support(10,0.5) | branch(options() | name('X') | stroke('warm') | width(3)) | name('t');
draw circle('t_X',2);"#).unwrap();
    assert!(
        f.items
            .iter()
            .any(|i| matches!(i,Item::Text{text,pos,..} if text=="X" && pos.x==70.))
    );
    assert!(
        f.items
            .iter()
            .any(|i| matches!(i,Item::Text{text,pos,..} if text=="4" && pos.x==220.))
    );
    assert!(f.items.iter().any(
        |i| matches!(i,Item::Line{style,pts,..} if style.width==3. && pts[1].x==120.)
    ));
    assert!(svg::to_svg(&f).contains(">0</text>"));
    assert!(pdf::to_pdf(&f).is_ok());
}

#[test]
fn collapsing_a_clade_removes_only_its_descendants() {
    let src = r#"draw circle('t_X',2);
 draw tree([10,60],"((A:2,B:2)X:2,C:4);") | depth(200) | gap(40) | name('t') | collapse('X');"#;
    let f = compile(src).unwrap();
    assert!(matches!(f.items[0], Item::Circle{center,..} if center.x==110.));
    assert!(
        f.items
            .iter()
            .any(|i| matches!(i,Item::Text{text,..} if text=="X"))
    );
    assert!(compile(&format!("{src} draw circle('t_A',2);")).is_err());
}

#[test]
fn invalid_tree_annotations_fail() {
    for opts in [
        "| collapse('A')",
        "| collapse('unknown')",
        "| support(10,2)",
        "| support(10,1.00000000001)",
        "| support(-1,0.5)",
        "| support(10,'north')",
        "| branch(options() | name('Q') | stroke('warm'))",
        "| branch(options() | name('A') | fill('warm'))",
        "| branch(options() | name('A') | width(3)) | branch(options() | name('A') | width(1))",
        "| mode('tidy') | support(10,0.5)",
        "| mode('chronogram')",
    ] {
        let src = format!(r#"draw tree([0,0],"(A,B);") | depth(120) {opts};"#);
        assert!(compile(&src).is_err(), "{src}");
    }
    assert!(
        compile(r#"draw tree([0,0],"(A:0,B:0);") | mode('chronogram') | depth(100);"#)
            .is_err()
    );
}
