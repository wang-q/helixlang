//! Native chemistry tokens and their UTF-8 offsets in the evaluated input.
use helixlang_syntax::chem::{self, Arrow, Part};

#[test]
fn reaction_and_condition_spans_address_the_whole_input() {
    let text = " CuSO4·5H2O <=>[Δ][[Fe(CN)6]^3-] ^{14}_{6}C(g) ^ ";
    let formula = chem::equation(text).unwrap();
    assert_eq!(formula.source(), text);
    let [
        Part::Element(cu),
        Part::Element(_),
        Part::Element(_),
        Part::Count(_),
        Part::Adduct,
        Part::Coefficient(five),
        Part::Element(_),
        Part::Count(_),
        Part::Element(_),
        Part::Arrow {
            kind: Arrow::Equilibrium,
            above,
            below,
        },
        Part::Isotope { mass, number },
        Part::Element(carbon),
        Part::State(state),
        Part::Gas,
    ] = formula.parts()
    else {
        panic!("{formula:?}")
    };
    assert_eq!(&text[cu.clone()], "Cu");
    assert_eq!(&text[five.clone()], "5");
    assert_eq!(&text[mass.clone()], "14");
    assert_eq!(&text[number.clone()], "6");
    assert_eq!(&text[carbon.clone()], "C");
    assert_eq!(&text[state.clone()], "(g)");
    let [Part::Word(delta)] = &**above else {
        panic!("{above:?}")
    };
    assert_eq!(&text[delta.clone()], "Δ");
    let [
        Part::Bracket('['),
        Part::Element(fe),
        ..,
        Part::Charge(charge),
    ] = &**below
    else {
        panic!("{below:?}")
    };
    assert_eq!(&text[fe.clone()], "Fe");
    assert_eq!(&text[charge.clone()], "3-");
}

#[test]
fn a_charge_and_a_separate_plus_have_different_roles() {
    let text = "Fe^3+ + e- ->[][80 °C] Fe^2+";
    let f = chem::equation(text).unwrap();
    let [
        Part::Element(_),
        Part::Charge(ion),
        Part::Plus,
        Part::Electron,
        Part::Arrow {
            kind: Arrow::Right,
            above,
            below,
        },
        Part::Element(_),
        Part::Charge(_),
    ] = f.parts()
    else {
        panic!("{f:?}")
    };
    assert_eq!(&text[ion.clone()], "3+");
    assert!(above.is_empty());
    let [Part::Temperature(t)] = &**below else {
        panic!("{below:?}")
    };
    assert_eq!(&text[t.clone()], "80");
}

#[test]
fn bad_conditions_keep_their_position_after_multibyte_symbols() {
    let text = "CuSO4·5H2O ->[Δ][Ca(OH2] B";
    let (offset, msg) = chem::equation(text).unwrap_err();
    assert_eq!(offset, text.find('(').unwrap());
    assert!(msg.contains("unclosed group"), "{msg}");
}

#[test]
fn identical_input_strings_keep_distinct_languages_before_layout() {
    use helixlang_syntax::{
        ast::{Formula, RowPiece, Stmt},
        parse::parse_subset,
    };
    let statements = parse_subset(
        r#"
        draw chem([0,0],"H2O");
        draw row([2,3],[math("H2O"),chem("H2O")]);
    "#,
    )
    .unwrap();
    let [
        Stmt::Math {
            formula: Formula::Chem(water),
            ..
        },
        Stmt::Row { pieces, .. },
    ] = &statements[..]
    else {
        panic!("{statements:?}")
    };
    let [
        RowPiece::Math(Formula::Tex(tex), _),
        RowPiece::Math(Formula::Chem(inline), _),
    ] = &pieces[..]
    else {
        panic!("{pieces:?}")
    };
    assert_eq!(tex.source(), "H2O");
    assert_eq!(water.source(), tex.source());
    assert_eq!(water, inline);
    assert!(matches!(
        water.parts(),
        [Part::Element(_), Part::Count(_), Part::Element(_)]
    ));
}
