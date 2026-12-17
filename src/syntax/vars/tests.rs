use super::format::{exact, number};
use super::*;

fn vars(pairs: &[(&str, Var)]) -> Vars {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_string(), value.clone()))
        .collect()
}

fn record(pairs: &[(&str, Var)]) -> Record {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_string(), value.clone()))
        .collect()
}

fn number_of(src: &str) -> String {
    substitute(src, &vars(&[("n", Var::Num(12.0))])).expect("bound")
}

#[test]
fn a_number_loses_its_trailing_zeroes() {
    assert_eq!(number_of("size=$n;"), "size=12;");
    assert_eq!(number(0.5), "0.5");
    assert_eq!(number(-0.25), "-0.25");
    // `-0.000000` would trim to `-0`, which is the same point and reads
    // like a mistake.
    assert_eq!(number(-1e-9), "0");
    // No exponent: the lexer takes digits and one dot only.
    assert!(!number(0.000001).contains('e'));
}

#[test]
fn a_variable_is_written_as_the_number_it_holds() {
    // 0.8 − 0.1 − 0.6 is 0.10000000000000003, not 0.1. Six places would
    // print `0.1`, and a label rounded from that would be rounding a
    // different number than the one the figure computed.
    let n = 0.8 - 0.1 - 0.6;
    let out = substitute("size=$n;", &vars(&[("n", Var::Num(n))])).expect("bound");
    assert_eq!(out, format!("size={n};"));
    assert_ne!(out, "size=0.1;");
    // A value that round-trips already is left short: a coordinate stays a
    // coordinate.
    assert_eq!(number_of("size=$n;"), "size=12;");
}

#[test]
fn a_number_that_is_not_a_number_prints_nothing_useful() {
    assert!(exact(f64::INFINITY).is_err());
    assert!(exact(f64::NAN).is_err());
}

#[test]
fn numbers_fill_the_two_halves_of_a_coordinate() {
    let out = substitute(
        "line ($x, $y) ($x, $y);",
        &vars(&[("x", Var::Num(-4.0)), ("y", Var::Num(2.5))]),
    )
    .expect("bound");
    assert_eq!(out, "line (-4, 2.5) (-4, 2.5);");
}

/// A point goes where a whole coordinate goes — `circle $at r=3` — which
/// is the shape a caller's layout hands over: one Vec2 per landmark.
#[test]
fn a_point_fills_a_whole_coordinate() {
    let out = substitute("circle $at r=3;", &vars(&[("at", Var::Point(1.5, 2.0))]))
        .expect("bound");
    assert_eq!(out, "circle (1.5, 2) r=3;");
}

#[test]
fn a_text_variable_arrives_already_quoted() {
    let out = substitute(
        "text (0, 0) $name anchor=w;",
        &vars(&[("name", Var::Text("偶然命中".to_string()))]),
    )
    .expect("bound");
    assert_eq!(out, "text (0, 0) \"偶然命中\" anchor=w;");
}

/// `item` 的第二个参数是一条算式，不只是一个数：那一行常常是某个数已经
/// 指着的行（光标下那一行、它后面那一行），让调用方再交一份"只有这一行的
/// 列"就是把同一个判据写两遍。
#[test]
fn an_item_is_named_by_a_number_the_figure_computes() {
    let rows = Var::Records(vec![
        record(&[("text", Var::Text("甲".to_string()))]),
        record(&[("text", Var::Text("乙".to_string()))]),
    ]);
    let out = substitute(
        "let at = $( $n - 1 );\nlet row = item( $rows, $at );\ntext (0, 0) $row:text;",
        &vars(&[("rows", rows), ("n", Var::Num(2.0))]),
    )
    .expect("bound");
    assert!(out.contains("\"乙\""), "{out}");
}

/// 越界说哪一列、要第几项；参数不是数，说它要一个数。
#[test]
fn an_item_says_what_it_could_not_find() {
    let rows = vars(&[("rows", Var::Records(vec![record(&[("k", Var::Num(1.0))])]))]);
    let found =
        substitute("let row = item( $rows, 3 );", &rows).expect_err("out of range");
    assert!(found[0].msg.contains("has no item 4"), "{found:?}");

    let found = substitute("let row = item( $rows, $missing );", &rows)
        .expect_err("no such name");
    assert!(found[0].msg.contains("second argument"), "{found:?}");
}

/// `$表[$词]:字段`：按名字取行。名字常常是调用方已经算出来的词（阶段名），
/// 所以整张表交过来、由图说读哪一行，而不是调用方把那一行先挑好。
#[test]
fn a_bracket_picks_the_row_its_name_names() {
    let rows = || {
        Var::Records(vec![
            record(&[
                ("key", Var::Word("ask".to_string())),
                ("nar", Var::Text("问".to_string())),
            ]),
            record(&[
                ("key", Var::Word("walk".to_string())),
                ("nar", Var::Text("走".to_string())),
            ]),
        ])
    };
    let out = substitute(
        "text (0, 0) $says[$stage]:nar;",
        &vars(&[("says", rows()), ("stage", Var::Word("walk".to_string()))]),
    )
    .expect("bound");
    assert!(out.contains("\"走\""), "{out}");

    // 裸词也一样：名字已经是字面的时候不必绕一个变量。
    let out = substitute("text (0, 0) $says[walk]:nar;", &vars(&[("says", rows())]))
        .expect("bound");
    assert!(out.contains("\"走\""), "{out}");
}

/// 表里的键可以在按行复制时取当前行：一张表的 `name` 指的是另一张表的行。
#[test]
fn a_bracket_reads_the_key_of_the_row_it_is_on() {
    let keys = || {
        Var::Records(vec![
            record(&[("name", Var::Word("one".to_string()))]),
            record(&[("name", Var::Word("two".to_string()))]),
        ])
    };
    let lines = || {
        Var::Records(vec![
            record(&[
                ("key", Var::Word("one".to_string())),
                ("text", Var::Text("第一行".to_string())),
            ]),
            record(&[
                ("key", Var::Word("two".to_string())),
                ("text", Var::Text("第二行".to_string())),
            ]),
        ])
    };
    let out = substitute(
        "text (0, $ys) $lines[$keys:name]:text for 2;",
        &vars(&[
            ("keys", keys()),
            ("lines", lines()),
            ("ys", Var::Nums(vec![10.0, 20.0])),
        ]),
    )
    .expect("bound");
    // 每一份问的是它自己那一行，而不是第一行两次。
    assert!(out.contains("\"第一行\""), "{out}");
    assert!(out.contains("\"第二行\""), "{out}");
    assert_eq!(out.matches("text").count(), 2, "{out}");

    // 字段名拼错：报出来的是这一行有哪些字段，不是一个空键。
    let found = substitute(
        "text (0, $ys) $lines[$keys:nam]:text for 2;",
        &vars(&[
            ("keys", keys()),
            ("lines", lines()),
            ("ys", Var::Nums(vec![10.0, 20.0])),
        ]),
    )
    .expect_err("no field");
    assert!(found[0].msg.contains("name"), "{found:?}");
}

/// 按名字取行而没有这一行：说表里有哪些名字，不悄悄退回第一行。
#[test]
fn a_bracket_says_which_rows_the_table_has() {
    let rows = vars(&[(
        "says",
        Var::Records(vec![record(&[
            ("key", Var::Word("ask".to_string())),
            ("nar", Var::Text("问".to_string())),
        ])]),
    )]);
    let found = substitute("text (0, 0) $says[walk]:nar;", &rows).expect_err("no row");
    assert!(found[0].msg.contains("ask"), "{found:?}");
}

/// The point of a run: one statement, one mark per datum. Written as a
/// loop it would be a picture assembled by a program.
#[test]
fn a_run_repeats_the_statement_once_per_element() {
    let out = substitute(
        "rect $a $b fill=accent;",
        &vars(&[
            ("a", Var::Points(vec![(0.0, 0.0), (1.0, 0.0)])),
            ("b", Var::Points(vec![(0.0, 2.0), (1.0, 3.0)])),
        ]),
    )
    .expect("bound");
    assert_eq!(
        out,
        "rect (0, 0) (0, 2) fill=accent; rect (1, 0) (1, 3) fill=accent;"
    );
}

/// A scalar in a repeated statement is the same in every copy — the bar's
/// width and the plot's floor are not per-bar facts.
#[test]
fn a_scalar_is_repeated_unchanged_inside_a_run() {
    let out = substitute(
        "line ($x, $base) ($x, $top) width=$w;",
        &vars(&[
            ("x", Var::Nums(vec![1.0, 2.0])),
            ("base", Var::Num(0.0)),
            ("top", Var::Num(5.0)),
            ("w", Var::Num(1.4)),
        ]),
    )
    .expect("bound");
    assert_eq!(
        out,
        "line (1, 0) (1, 5) width=1.4; line (2, 0) (2, 5) width=1.4;"
    );
}

/// A table row: several values that are one datum. Reading them by field
/// keeps the row together — a caller builds one row, not six lists that must
/// line up — and a statement says which column it wants.
#[test]
fn a_record_column_reads_one_field_per_copy() {
    let rows = vec![
        record(&[
            ("p1", Var::Num(0.8)),
            ("name", Var::Text("L01".to_string())),
        ]),
        record(&[
            ("p1", Var::Num(0.4)),
            ("name", Var::Text("L02".to_string())),
        ]),
    ];
    let out = substitute(
        "text ($x, 0) $loci:name; rect (0, 0) ($( $x * $loci:p1 ), 1);",
        &vars(&[("loci", Var::Records(rows)), ("x", Var::Num(10.0))]),
    )
    .expect("bound");
    assert_eq!(
        out,
        "text (10, 0) \"L01\"; text (10, 0) \"L02\"; \
         rect (0, 0) (8, 1); rect (0, 0) (4, 1);"
    );
}

#[test]
fn a_row_is_not_a_value_a_slot_can_take() {
    let rows = vec![record(&[("p1", Var::Num(0.8))])];
    let whole = substitute("rect $loci (1, 1);", &vars(&[("loci", Var::Records(rows))]))
        .expect_err("a record is several values");
    assert!(whole[0].msg.contains("is a record"), "{}", whole[0].msg);

    let missing = substitute(
        "rect (0, 0) ($( $loci:p9 ), 1);",
        &vars(&[("loci", Var::Records(vec![record(&[("p1", Var::Num(0.8))])]))]),
    )
    .expect_err("no such field");
    assert!(missing[0].msg.contains("p9"), "{}", missing[0].msg);
    assert!(missing[0].msg.contains("p1"), "{}", missing[0].msg);

    let scalar = substitute("rect (0, 0) ($x:p1, 1);", &vars(&[("x", Var::Num(1.0))]))
        .expect_err("a number has no fields");
    assert!(
        scalar[0].msg.contains("is not a record"),
        "{}",
        scalar[0].msg
    );
}

/// A run of words is how a chart colours its own bars: the classification
/// is the caller's, the colour is the file's.
#[test]
fn a_run_of_words_fills_the_same_slot_each_time() {
    let out = substitute(
        "text $at \"x\" color=$tint;",
        &vars(&[
            ("at", Var::Points(vec![(0.0, 0.0), (1.0, 1.0)])),
            (
                "tint",
                Var::Words(vec!["accent".to_string(), "warm".to_string()]),
            ),
        ]),
    )
    .expect("bound");
    assert_eq!(
        out,
        "text (0, 0) \"x\" color=accent; text (1, 1) \"x\" color=warm;"
    );
}

#[test]
fn two_runs_of_different_lengths_are_refused() {
    let diags = substitute(
        "rect $a $b;",
        &vars(&[
            ("a", Var::Points(vec![(0.0, 0.0), (1.0, 0.0)])),
            ("b", Var::Points(vec![(0.0, 2.0)])),
        ]),
    )
    .expect_err("lengths disagree");
    assert_eq!(diags.len(), 1);
    assert!(diags[0].msg.contains("same length"), "{}", diags[0].msg);
}

/// The comment above a repeated statement stays where the author put it,
/// and the copies stay on the line the statement starts on — that line is
/// what a diagnostic names.
#[test]
fn a_comment_is_printed_once_and_the_copies_stay_on_their_line() {
    let src = "// three columns\nline ($x, 0) ($x, 1);\n";
    let out =
        substitute(src, &vars(&[("x", Var::Nums(vec![1.0, 2.0, 3.0]))])).expect("bound");
    assert_eq!(
        out,
        "// three columns\nline (1, 0) (1, 1); line (2, 0) (2, 1); line (3, 0) (3, 1);\n"
    );
    assert_eq!(out.lines().count(), src.lines().count());
}

/// A run is not a slot type: it copies the whole statement, so a run of
/// radii is a run of concentric circles. That is a scatter plot's shape as
/// much as a bar chart's, and it is the caller's job to give a run of the
/// right length, not the language's to guess.
#[test]
fn a_run_of_radii_is_a_run_of_concentric_circles() {
    let out = substitute(
        "circle (0, 0) r=$n;",
        &vars(&[("n", Var::Nums(vec![1.0, 2.0]))]),
    )
    .expect("bound");
    assert_eq!(out, "circle (0, 0) r=1; circle (0, 0) r=2;");
}

#[test]
fn a_word_arrives_without_quotes() {
    let out = substitute(
        "rect (0, 0) (1, 1) fill=$c;",
        &vars(&[("c", Var::Word("accent".to_string()))]),
    )
    .expect("bound");
    assert_eq!(out, "rect (0, 0) (1, 1) fill=accent;");
}

#[test]
fn a_dollar_inside_a_string_is_a_price() {
    let src = "text (0, 0) \"$10\";";
    assert_eq!(substitute(src, &Vars::new()).expect("nothing to bind"), src);
}

/// 字体的数跟着语言来（§2.12）：图不必被交一个度量，也不许自己再定一次。
///
/// 这一条守的是"一个度量一处定义"——`0.335` 抄进文件时，换字体不会跟着走；而
/// `$mono_half` 读的是渲染端也读的那张表。
#[test]
fn the_fonts_numbers_come_with_the_language() {
    let src = "text (0, $( $mono_half * 12 )) \"x\" mono;";
    let out = substitute(src, &Vars::new()).expect("the metric is bound");
    assert_eq!(out, "text (0, 4.02) \"x\" mono;");

    let shadow =
        substitute("let mono_half = 0.335;", &Vars::new()).expect_err("not the file's");
    assert!(
        shadow[0].msg.contains("already defined earlier"),
        "{}",
        shadow[0].msg
    );

    // 调用方可以顶掉一个——这是测试钉住一个度量的方式，也是唯一的正经理由。
    let pinned = substitute(src, &vars(&[("mono_half", Var::Num(1.0))])).expect("bound");
    assert_eq!(pinned, "text (0, 12) \"x\" mono;");
}

#[test]
fn a_dollar_inside_a_comment_is_a_comment() {
    let src = "line (0, 0) (1, 1); // $n is left for later\n";
    assert_eq!(substitute(src, &Vars::new()).expect("nothing to bind"), src);
}

/// A misspelt name is the mistake an author actually makes, and the
/// message should say which name is close instead of only that this one is
/// unknown.
#[test]
fn an_unbound_variable_points_at_its_line_and_suggests_a_name() {
    let diags = substitute(
        "line (0, 0) (1, 1);\ntext ($tick_x, 0) \"16\";\n",
        &vars(&[("tick_xy", Var::Num(1.0))]),
    )
    .expect_err("unbound");
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].line, 2);
    assert_eq!(diags[0].col, 7);
    assert!(diags[0].msg.contains("tick_x"), "{}", diags[0].msg);
    assert!(diags[0].msg.contains("tick_xy"), "{}", diags[0].msg);
}

#[test]
fn a_bare_dollar_says_what_it_needs() {
    let diags = substitute("line ($, 0) (1, 1);", &Vars::new()).expect_err("bare");
    assert!(
        diags[0].msg.contains("followed by a name"),
        "{}",
        diags[0].msg
    );
}

#[test]
fn a_quote_in_a_text_variable_is_refused_rather_than_escaped() {
    let diags = substitute(
        "text (0, 0) $t;",
        &vars(&[("t", Var::Text("a \"quote\"".to_string()))]),
    )
    .expect_err("no escapes in the language");
    assert!(diags[0].msg.contains("quote"), "{}", diags[0].msg);
}

#[test]
fn every_missing_name_is_reported_in_one_pass() {
    let diags = substitute("line ($a, 0) ($b, 0);", &Vars::new()).expect_err("two");
    assert_eq!(diags.len(), 2);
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

/// The sentence and the drawing read one bag: the sentence carries the
/// holes, the bag carries the numbers.
#[test]
fn a_text_value_has_its_holes_filled_from_the_same_bag() {
    let out = substitute(
        "text (0, 0) $line size=20;",
        &vars(&[
            (
                "line",
                Var::Text("第 {index:0} 个位点：差 {gap}".to_string()),
            ),
            ("index", Var::Num(3.0)),
            ("gap", Var::Num(0.08)),
        ]),
    )
    .expect("bound");
    assert_eq!(out, "text (0, 0) \"第 3 个位点：差 0.08\" size=20;");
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

/// A hole naming a column, or naming nothing, is a mistake the author
/// should hear about where they wrote the `$`.
#[test]
fn a_hole_that_cannot_be_filled_is_reported_where_the_sentence_enters() {
    let missing = substitute(
        "text (0, 0) $line;",
        &vars(&[("line", Var::Text("{gap}".to_string()))]),
    )
    .expect_err("no value");
    assert!(missing[0].msg.contains("gap"), "{}", missing[0].msg);

    let column = substitute(
        "text (0, 0) $line;",
        &vars(&[
            ("line", Var::Text("{gap}".to_string())),
            ("gap", Var::Nums(vec![0.1, 0.2])),
        ]),
    )
    .expect_err("a column is not one number");
    assert!(column[0].msg.contains("holds a run"), "{}", column[0].msg);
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

/// 一句话里的数与它旁边那一行印法相同：p 值句读 `{p:p}`，计数句读 `{n:si}`。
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
    // 卡片那一类：整数不带点，半格留着。
    assert_eq!(
        interpolate("{weight:plain} · {share:plain}", &bag).unwrap(),
        "6 · 32.5"
    );
    // 印法名与位数的位置是同一个，写错一个要说清楚两种都收。
    let wrong = interpolate("{p:percent}", &bag).expect_err("no such form");
    assert!(wrong.contains("format name"), "{wrong}");
}

/// 一句话里的数也有两种读法：`{x:2}` 是最多两位（0.5 印 `0.5`），
/// `{x:.2}` 是就两位（0.5 印 `0.50`）。账本那句与表盘那一列用同一个说法。
/// 句子里的差额：`{d:signed}` 与图里的 `format=signed` 同一个出口。
#[test]
fn a_hole_can_keep_its_sign() {
    let bag = vars(&[("d", Var::Num(-0.18)), ("z", Var::Num(0.0))]);
    assert_eq!(interpolate("D = {d:signed}", &bag).unwrap(), "D = -0.180");
    assert_eq!(interpolate("D = {z:signed}", &bag).unwrap(), "D = +0.000");
}

/// 一个对数几率分数：一位、符号常在——`0` 是"与随机一样"，不是"没数到"。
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

/// 一个整位分：两位、符号常在。它的来源只到百分之一位，第三位
/// 永远是 0——`signed` 会把每一格印成 `+2.060`。
#[test]
fn a_bit_score_keeps_two_places_and_its_sign() {
    let bag = vars(&[
        ("top", Var::Num(2.06)),
        ("miss", Var::Num(-0.26)),
        ("lev", Var::Num(0.0)),
    ]);
    assert_eq!(interpolate("{top:bits}", &bag).unwrap(), "+2.06");
    assert_eq!(interpolate("{miss:bits}", &bag).unwrap(), "-0.26");
    // 零是"这一列四票都不给这个字母"，不是"没量到"：它照样带正号。
    assert_eq!(interpolate("{lev:bits}", &bag).unwrap(), "+0.00");
}

/// 一句话里的数也有两种读法：`{x:2}` 是最多两位（0.5 印 `0.5`），
/// `{x:.2}` 是就两位（0.5 印 `0.50`）。账本那句与表盘那一列用同一个说法。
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
    // `.` 后面只能跟位数：写个别的字，两种写法都要在报错里点名。
    let diags = interpolate("{half:.x}", &bag).expect_err("not a count of places");
    assert!(
        diags.contains("digit count") && diags.contains("format name"),
        "{diags}"
    );
    let too_fine = interpolate("{half:.7}", &bag).expect_err("finer than a figure");
    assert!(too_fine.contains("six digits"), "{too_fine}");
}

/// 一页自己定的数能从编译结果里读回来：`let` 是版面做的决定，读它的人
/// 不该再抄一份。
#[test]
fn a_page_hands_back_the_numbers_it_defined() {
    let (text, lets) = substitute_lets(
        "let half = $( $w * 0.5 );\nrect (0, 0) (1, $half);",
        &vars(&[("w", Var::Num(80.0))]),
    )
    .expect("bound");
    // `let` 那一行留一个空行占位（诊断要按原行号指），所以两头去空白。
    assert_eq!(text.trim(), "rect (0, 0) (1, 40);");
    assert_eq!(lets.get("half"), Some(&Var::Num(40.0)));
    // 一摞数也是一条 `let`，读回来还是那一摞。
    let (_, lets) = substitute_lets("let row = $( $i * 2 ) for 3;", &Vars::new())
        .expect("a run of three");
    assert_eq!(lets.get("row"), Some(&Var::Nums(vec![2.0, 4.0, 6.0])));
}

/// 交出去的那袋数不是这一页写的，读回来不该有它们；字体的五个度量也一样
/// ——问"这一页决定了什么"，不能听见自己刚才说的话。
#[test]
fn the_bag_and_the_font_are_not_the_page_s_own_numbers() {
    let (_, lets) = substitute_lets(
        "let half = $( $ui_half * 2 );",
        &vars(&[("w", Var::Num(80.0))]),
    )
    .expect("the metric is bound");
    assert_eq!(
        lets.get("half"),
        Some(&Var::Num(f64::from(
            crate::font::Face::Ui.half(Font::builtin()) * 2.0,
        )))
    );
    assert!(
        !lets.contains_key("w"),
        "the caller's bag is not the page's"
    );
    assert!(!lets.contains_key("ui_half"));
}
