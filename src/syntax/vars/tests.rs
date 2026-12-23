use super::*;

fn vars(pairs: &[(&str, Var)]) -> Vars {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_string(), value.clone()))
        .collect()
}

/// Two places is the default because that is what a reader expects; the
/// point's last zero stays so a zero reads `0.0` and not `0.`.
#[test]
fn a_sentence_spells_a_number_the_way_the_figure_has() {
    assert_eq!(spell(0.14, 2), "0.14");
    assert_eq!(spell(0.4, 2), "0.4");
    assert_eq!(spell(0.0, 2), "0.0");
    assert_eq!(spell(3.0, 2), "3.0");
    assert_eq!(spell(10.0, 2), "10.0");
    assert_eq!(spell(0.1869, 2), "0.19");
    assert_eq!(spell(12.0, 0), "12");
    assert_eq!(spell(0.1869, 0), "0");
    assert_eq!(spell(0.1869, 3), "0.187");
}

/// A sentence may name another sentence — the report's last line names
/// one of four verdicts — and the inner one is not opened again.
#[test]
fn a_hole_may_hold_a_sentence_that_has_no_holes_of_its_own() {
    let out = interpolate(
        "{ratio} 走完 {share:0}%：{verdict}",
        &vars(&[
            ("ratio", Var::Num(0.14)),
            ("share", Var::Num(34.0)),
            ("verdict", Var::Text("有一部分分化".to_string())),
        ]),
    )
    .expect("filled");
    assert_eq!(out, "0.14 走完 34%：有一部分分化");
}

#[test]
fn explicit_templates_require_scalars() {
    let missing = interpolate("{gap}", &Vars::new()).unwrap_err();
    assert!(missing.contains("gap"));
    let column =
        interpolate("{gap}", &vars(&[("gap", Var::Nums(vec![0.1, 0.2]))])).unwrap_err();
    assert!(column.contains("holds a run"));
}

#[test]
fn a_hole_asks_for_a_whole_number_with_a_zero() {
    let diags = interpolate("{gap:x}", &vars(&[("gap", Var::Num(0.5))]))
        .expect_err("not a count of places");
    assert!(diags.contains("digit count"), "{diags}");
    let too_fine = interpolate("{gap:7}", &vars(&[("gap", Var::Num(0.5))]))
        .expect_err("finer than a figure");
    assert!(too_fine.contains("six digits"), "{too_fine}");
}

#[test]
fn a_hole_may_name_one_of_the_forms() {
    let bag = vars(&[
        ("p", Var::Num(0.00002)),
        ("flat", Var::Num(0.0025)),
        ("hits", Var::Num(0.003361)),
        ("n", Var::Num(1234567.0)),
        ("n_neg", Var::Num(-1234567.0)),
        ("db", Var::Num(1.5e12)),
        ("db_neg", Var::Num(-1.5e12)),
        ("weight", Var::Num(6.0)),
        ("share", Var::Num(32.5)),
    ]);
    assert_eq!(
        interpolate("{p:p} · {flat:p} · {hits:sci} · {n:si} · {db:bases}", &bag)
            .unwrap(),
        "2e-5 · 0.0025 · 0.00336 · 1.2M · 1.5 Tb"
    );
    assert_eq!(
        interpolate("{n_neg:si} · {db_neg:bases}", &bag).unwrap(),
        "-1.2M · -1.5 Tb"
    );
    assert_eq!(
        interpolate("{weight:plain} · {share:plain}", &bag).unwrap(),
        "6 · 32.5"
    );
    let wrong = interpolate("{p:percent}", &bag).expect_err("no such form");
    assert!(wrong.contains("format name"), "{wrong}");
}

#[test]
fn a_hole_can_keep_its_sign() {
    let bag = vars(&[("d", Var::Num(-0.18)), ("z", Var::Num(0.0))]);
    assert_eq!(interpolate("D = {d:signed}", &bag).unwrap(), "D = -0.180");
    assert_eq!(interpolate("D = {z:signed}", &bag).unwrap(), "D = +0.000");
}

#[test]
fn a_score_keeps_one_place_and_says_minus_infinity() {
    let bag = vars(&[
        ("up", Var::Num(0.94)),
        ("down", Var::Num(-2.1)),
        ("flat", Var::Num(0.0)),
    ]);
    assert_eq!(interpolate("{up:score}", &bag).unwrap(), "+0.9");
    assert_eq!(interpolate("{down:score}", &bag).unwrap(), "-2.1");
    assert_eq!(interpolate("{flat:score}", &bag).unwrap(), "+0.0");
}

#[test]
fn a_bit_score_keeps_two_places_and_its_sign() {
    let bag = vars(&[
        ("top", Var::Num(2.06)),
        ("miss", Var::Num(-0.26)),
        ("lev", Var::Num(0.0)),
    ]);
    assert_eq!(interpolate("{top:bits}", &bag).unwrap(), "+2.06");
    assert_eq!(interpolate("{miss:bits}", &bag).unwrap(), "-0.26");
    assert_eq!(interpolate("{lev:bits}", &bag).unwrap(), "+0.00");
}

#[test]
fn a_hole_can_keep_its_places_the_way_a_dial_does() {
    let bag = vars(&[
        ("half", Var::Num(0.5)),
        ("one", Var::Num(1.0)),
        ("third", Var::Num(0.3333)),
    ]);
    assert_eq!(
        interpolate("{half:2} · {half:.2}", &bag).unwrap(),
        "0.5 · 0.50"
    );
    assert_eq!(
        interpolate("{one:2} · {one:.2}", &bag).unwrap(),
        "1.0 · 1.00"
    );
    assert_eq!(
        interpolate("{third:.3} · {third:3}", &bag).unwrap(),
        "0.333 · 0.333"
    );
    let diags = interpolate("{half:.x}", &bag).expect_err("not a count of places");
    assert!(
        diags.contains("digit count") && diags.contains("format name"),
        "{diags}"
    );
    let too_fine = interpolate("{half:.7}", &bag).expect_err("finer than a figure");
    assert!(too_fine.contains("six digits"), "{too_fine}");
}

#[test]
fn typed_scalar_inputs_keep_their_precision_in_explicit_templates() {
    use crate::expr::Value;
    let vars = vars(&[
        ("n", Value::Int(9_007_199_254_740_993).into()),
        ("a", Value::Float(0.5).into()),
        ("s", Value::Text("001".into()).into()),
        ("null", Value::Null.into()),
    ]);
    assert_eq!(
        interpolate("{s} {n:0} {n:bits} {a:.2}", &vars).unwrap(),
        "001 9007199254740993 +9007199254740993.00 0.50"
    );
    assert!(interpolate("{null}", &vars).is_err());
}

#[test]
fn scientific_labels_keep_whole_zeroes_and_format_subnormal_values() {
    for (value, expected) in [
        (100., "100"),
        (-120., "-120"),
        (0.0012, "0.0012"),
        (f64::from_bits(1), "4.9e-324"),
        (f64::MAX, "1.8e308"),
    ] {
        assert_eq!(printed(value, "sci"), expected);
    }
}
