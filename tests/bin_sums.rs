//! Counting and summing share the exact same cells, including unoccupied ones.
use helixlang::{Font, Var, Vars, compile_with, execute_with, expr::Value, svg, table};

const DATA: &str = "x\ty\tw\n0\t0\t0.5\n0.5\t1\t1.5\n1\t0\t2.25\n2\t1\t0.75\n4\t1\t0\n5\t1\t1.25\n6\t3\t2\n";
const START: &str = "import('plot.hxs') as @p;
    [0,1,3,4,5,6] as @xe;[0,1,3] as @ye;
    [0,0.5,1,2,4,5,6] as @x;[0,1,0,1,1,1,3] as @y;
    [0.5,1.5,2.25,0.75,0,1.25,2] as @w;";
fn columns(text: &str) -> Vars {
    Vars::from([(
        "t".into(),
        Var::Columns("t".into(), table::read_columns(text).unwrap()),
    )])
}
fn check(expr: &str) {
    let source = format!("{START}{expr}");
    assert_eq!(
        execute_with(&source, &columns(DATA))
            .unwrap_or_else(|e| panic!("{expr}: {e:?}"))
            .result,
        Some(Value::Bool(true)),
        "{expr}"
    );
}

#[test]
fn rounded_quotients_do_not_move_a_sample_across_a_supplied_edge() {
    check(
        r#"1/9 as @step;
        map(range(0,10),i=>@i*@step) as @edges;
        item(@edges,7) as @x7;
        [0,0.7777777777777776,@x7,0.7777777777777778,1] as @samples;
        [0,0,0,0,1] as @other;
        [1,0,0,0,0,0,1,2,0] as @first;
        bin_counts(@samples,@edges,@other,[0,0.5,1])==[@first,[0,0,0,0,0,0,0,0,1]]
        and map(bin_counts(@other,[0,0.5,1],@samples,@edges),r=>first(@r))==@first"#,
    );
}

#[test]
fn exact_edges_apply_to_counts_and_sums_in_both_dimensions() {
    for expr in [
        "bin_sums(@x,@xe,@w) as @b;
            [@b:count,@b:sum]==[[2,2,0,1,2],[2,3,0,0,3.25]] and @b:x_edges==@xe
            and is_null(@b:y_edges) and is_null(@b:negative_row)
            and @b==bin_sums(@t,'x',@xe,'w') and @b:count==bin_counts(@x,@xe)",
        "bin_sums(@x,@xe,@y,@ye,@w) as @g;
            @g:count==[[1,1,0,0,0],[1,1,0,1,2]]
            and @g:sum==[[0.5,2.25,0,0,0],[1.5,0.75,0,0,3.25]]
            and @g:x_edges==@xe and @g:y_edges==@ye
            and @g==bin_sums(@t,'x',@xe,'y',@ye,'w')",
        "bin_sums(@t,'y',@ye,'x',@xe,'w') as @b;@b:count==[[1,1],[1,1],[0,0],[0,1],[0,2]]
            and @b:sum==[[0.5,1.5],[2.25,0.75],[0,0],[0,0],[0,3.25]]",
        "bin_sums([], [0,1],[],[2,3,4],[]) as @b;@b:count==[[0],[0]] and @b:sum==[[0],[0]]",
        "9007199254740992 as @b;bin_sums([@b,@b+1,@b+3],[float(@b),@b+1,@b+2,@b+4],[2,3,-1]) as @s;
            @s:count==[1,1,1] and @s:sum==[2,3,-1] and @s:negative_row==3",
        "bin_sums([1,1,1],[0,1],[1e16,1,-1e16]) as @b;@b:sum==[1]",
        "bin_sums([1,1],[0,1],[9007199254740993,-9007199254740992]) as @b;@b:sum==[1]",
    ] {
        check(expr);
    }
}

#[test]
fn probabilities_require_every_weight_and_integrate_over_unequal_widths() {
    for expr in [
        "bin_sums(@t,'x',@xe,'w') as @b;@p:stat:bin_means(@b)==[1,1.5,null,0,1.625]",
        "bin_sums(@x,@xe,@w) as @b; @p:stat:bin_weights(@b) as @q;
            @q:share==[2/8.25,3/8.25,0,0,3.25/8.25] and item(@q:density,1)==1.5/8.25
            and abs(sum(map(zip_strict(@q:density,[1,2,1,1,1]),([h,w])=>@h*@w))-1)<1e-14
            and abs(item(@q:cumulative,2)-5/8.25)<1e-14 and last(@q:cumulative)==1",
        "bin_sums(@t,'x',@xe,'y',@ye,'w') as @g; @p:stat:bin_weights(@g) as @a;
            @p:stat:bin_means(@g)==[[0.5,2.25,null,null,null],[1.5,0.75,null,0,1.625]]
            and item(last(@a:density),1)==0.75/8.25/4
            and abs(item(last(@a:cumulative),1)-5/8.25)<1e-14
            and abs(last(last(@a:cumulative))-1)<1e-14",
        "bin_sums([0,0,1],[0,1,2],[-2,3,-5]) as @s;@s:negative_row==1 and @p:stat:bin_means(@s)==[0.5,-5]",
        "9007199254740992 as @b; bin_sums([@b+1],[@b+1,float(@b+4)],[1]) as @s;@p:stat:bin_weights(@s) as @q; @q:density==[1/3]",
    ] {
        check(expr);
    }
}

#[test]
fn cumulative_weights_normalize_after_summing_each_rectangle() {
    for expr in [
        "range(0,10) as @i;range(0,11) as @e;map(@i,i=>1) as @v;
            @p:stat:bin_weights(bin_sums(@i,@e,@v)) as @w;
            @w:cumulative==map(@i,x=>(@x+1)/10)",
        "range(0,10) as @i;range(0,11) as @e;map(@i,i=>1) as @v;
            @p:stat:bin_weights(bin_sums(@i,@e,@i,@e,@v)) as @w;
            last(@w:cumulative)==map(@i,x=>(@x+1)/10)",
        "concat(map(range(0,10),i=>1e-124),[1e200]) as @v;
            @p:stat:bin_weights(bin_sums(range(0,11),range(0,12),@v)) as @w;
            first(@w:share)==0 and item(@w:cumulative,9)>0 and last(@w:cumulative)==1",
    ] {
        check(expr);
    }
}

#[test]
fn a_subnormal_share_or_area_need_not_lose_precision_in_the_density() {
    for expr in [
        "bin_sums([0,1],[0,1e-200,1],[6e-124,1e200]) as @g;
            @p:stat:bin_weights(@g) as @w; abs(first(@w:density)/6e-124-1)<1e-12",
        "bin_sums([0,1],[0,1e-200,1],[0,1],[0,6e-124,1],[6e-124,1e100]) as @g;
            @p:stat:bin_weights(@g) as @w; abs(first(first(@w:density))/1e100-1)<1e-12",
        "bin_sums([0,1],[0,1e-300,1],[1e-300,1e300]) as @g;
            @p:stat:bin_weights(@g) as @w; abs(first(@w:density)/1e-300-1)<1e-12",
    ] {
        check(expr);
    }
}

#[test]
fn invalid_weights_bad_shapes_and_shared_limits_report_the_cause() {
    let vars = columns(DATA);
    for (expr, reason) in [
        ("bin_sums([0,1],[0,1],[1])", "equal lengths"),
        ("bin_sums([0],[0,1],[0,1],[0,1],[1])", "equal lengths"),
        ("bin_sums(@t,'x',@xe,'z')", "column `z`"),
        ("bin_sums(@t,'x',@xe,[])", "column name"),
        ("bin_sums([1,2],[0,1],[3,4])", "outside bin edges at row 2"),
        ("bin_sums([0,1],[0,1],[1,null])", "row 2"),
        ("bin_sums([0,1],[0,1],[1,1/0])", "row 2"),
        ("bin_sums([0,1],[0,1],[1e308,1e308])", "row 2"),
        ("bin_sums([1],[0,1,1],[1])", "increase"),
        ("bin_sums([],range(0,252),[],range(0,201),[])", "100000"),
        (
            "bin_sums([],range(0,251),[],range(0,201),[]) as @b; bin_counts([],[0,1])",
            "100000",
        ),
        ("@p:stat:bin_weights(bin_sums([1,1],[0,1],[4,-2]))", "row 2"),
        (
            "@p:stat:bin_weights(bin_sums([1,1],[0,1],[0,0]))",
            "positive",
        ),
        ("@p:stat:bin_weights(bin_sums([],[0,1],[]))", "positive"),
        (
            "@p:stat:bin_weights(bin_sums([1],[-1e308,1e308],[2]))",
            "width",
        ),
    ] {
        let ds = execute_with(&format!("{START}{expr}"), &vars).unwrap_err();
        assert!(ds.iter().any(|e| e.msg.contains(reason)), "{expr} {ds:?}");
    }
}

#[test]
fn one_imported_table_can_drive_both_a_count_and_a_weighted_heatmap() {
    let source = format!(
        "{START}
        bin_sums(@t,'x',@xe,'y',@ye,'w') as @b;
        each [[@b:count,0],[@b:sum,190]] as [@z,@offset] {{
            @p:geom:tiles(@z,@xe,@ye) as @g;
            draw chart([@offset,0],[@offset+160,100])
                | tile(@g | with(domain=[0,4],palette=['paper','accent']));
        }}"
    );
    let f = compile_with(&source, &columns(DATA)).unwrap();
    let arrays = source.replace("@t,'x',@xe,'y',@ye,'w'", "@x,@xe,@y,@ye,@w");
    assert_eq!(
        svg::to_svg(&f),
        svg::to_svg(&helixlang::compile(&arrays).unwrap())
    );
}

#[test]
#[ignore = "checks the million-row weighted table and shared work budget"]
fn million_row_aggregation_matches_integer_arithmetic() {
    use std::fmt::Write;
    let mut t = "x\ty\tw\n".to_owned();
    let mut counts = [0; 100];
    let mut sums = [0; 100];
    let corners = [
        (0, 0),
        (1000, 1000),
        (1000, 0),
        (0, 1000),
        (100, 200),
        (99, 199),
    ];
    for i in 0..1_000_000usize {
        let (x, y) = corners
            .get(i)
            .copied()
            .unwrap_or(((i * 73) % 1001, ((i / 100) * 101 + i * 37) % 1001));
        let k = (y / 100).min(9) * 10 + (x / 100).min(9);
        let w = if k == 16 { 0 } else { i * 7 % 29 };
        counts[k] += 1;
        sums[k] += w;
        writeln!(&mut t, "{x}\t{y}\t{}", w as f64 / 4.).unwrap();
    }
    let vars = columns(&t);
    let src = "map(range(0,11),i=>100*@i) as @e; bin_sums(@t,'x',@e,'y',@e,'w')";
    let code = format!(
        "{src} as @b; flatten(@b:count)=={counts:?} and map(flatten(@b:sum),v=>@v*4)=={sums:?}"
    );
    let mut profile = helixlang::WorkProfile::default();
    let run =
        helixlang::execute_with_profile(&code, &vars, Font::builtin(), &mut profile)
            .unwrap();
    assert_eq!(run.result, Some(Value::Bool(true)));
    assert!(profile.charged < 100_000);
    let errors = execute_with(
        &format!("{src} as @a; map(range(0,3),i=>bin_sums(@t,'x',@e,'y',@e,'w'))"),
        &vars,
    )
    .unwrap_err();
    assert!(errors[0].msg.contains("10000000"), "{errors:?}");
}
