//! Check statistical values before rendering, including empty bins and ties.
use helixlang_engine::{compile, execute};
const LIB: &str = "import('plot.hxs') as @plot;";
fn check(body: &str) {
    let source = format!("{LIB}{body}");
    assert_eq!(
        execute(&source)
            .unwrap_or_else(|e| panic!("{body} {e:?}"))
            .result,
        execute("true").unwrap().result,
        "{body}"
    );
}
#[test]
fn bin_edges_are_compared_before_drawing_rounding() {
    for s in [
        "bin_counts([0,1,1,3,5.5,6],range(0,7))==[1,2,0,1,0,2]",
        "bin_counts([],[-1,0,1])==[0,0]",
        "bin_counts([0.3],[0,0.1+0.2,1])==[1,0]",
        "bin_counts([0.1+0.2],[0,0.3,1])==[0,1]",
        "bin_counts([0,1,1,1,3],[0,1,3],[0,0,2,2,4],[0,2,4])==[[1,1],[0,3]]",
        "@plot:stat:bin([0,1,1,3,5.5],[0,1,3,6]) as @g; [@g:x,@g:upper,@g:y]==[[0,1,3],[1,3,6],[1,2,2]]",
        "@plot:stat:bin_density([0,1,1,3,5.5],[0,1,3,6]) as @g; @g:y==[0.2,0.2,2/15]",
        "@plot:geom:tiles([[1,1],[0,3]],[0,1,3],[0,2,4]) as @t; [@t:x,@t:upper,@t:low,@t:high,@t:tone]==[[0,1,0,1],[1,3,1,3],[0,0,2,2],[2,2,4,4],[1,1,0,3]]",
        "@plot:stat:smooth_grid([[1,0,0],[0,0,0],[0,0,0]]) as @a;abs(sum(map(@a,r=>sum(@r)))-1)<1e-10 and last(last(@a))==0 and last(first(@a))==0",
        "@plot:stat:smooth_grid([[1]])==[[1]]",
    ] {
        check(s);
    }
}
#[test]
fn small_irregular_grids_agree_with_independent_cell_filters() {
    let mut state = 73u32;
    let mut sample = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state % 21
    };
    for n in 0..50 {
        let xs: Vec<_> = (0..n).map(|_| sample()).collect();
        let ys: Vec<_> = (0..n).map(|_| sample()).collect();
        let grid: Vec<Vec<_>> = [0, 7, 8, 21]
            .windows(2)
            .map(|y| {
                [0, 1, 11, 15, 21]
                    .windows(2)
                    .map(|x| {
                        xs.iter()
                            .zip(&ys)
                            .filter(|&(&a, &b)| {
                                x[0] <= a && a < x[1] && y[0] <= b && b < y[1]
                            })
                            .count()
                    })
                    .collect()
            })
            .collect();
        let s = format!("bin_counts({xs:?},[0,1,11,15,20],{ys:?},[0,7,8,20])=={grid:?}");
        assert_eq!(execute(&s).unwrap().result, execute("true").unwrap().result);
    }
}
#[test]
fn gaussian_area_symmetry_repeats_and_units() {
    for s in [
        "abs(first(@plot:stat:kde([0],[0],1))-0.3989422804014327)<1e-12",
        "@plot:stat:kde([-1,1],[-2,0,2],1) as @a; first(@a)==last(@a) and @a==@plot:stat:kde([-1,1,-1,1],[-2,0,2],1)",
        "map(range(-800,801),i=>@i/100) as @x; @plot:stat:kde([0],@x,1) as @p; abs((sum(@p)-first(@p))/100-1)<1e-10",
        "first(@plot:stat:kde([1,1],[1],2))*2==first(@plot:stat:kde([0],[0],1))",
    ] {
        check(s);
    }
}
#[test]
fn quantile_interpolation_and_inclusive_fences() {
    for s in [
        "@plot:stat:five([5])==[5,5,5,5,5]",
        "@plot:stat:five([4,1,2,3])==[1,1.75,2.5,3.25,4]",
        "@plot:stat:boxplot([1,2,2,3,12]) as @q;@q:five==[1,2,2,3,3] and @q:outliers==[12]",
        "@plot:stat:boxplot([-3,0,1,2,5]) as @q;@q:outliers==[] and @q:five==[-3,0,1,2,5]",
        "@plot:stat:boxplot([0,0,0,0,0,0,0,9,9]) as @q;@q:outliers==[9,9] and @q:five==[0,0,0,0,0]",
    ] {
        check(s);
    }
    compile(&format!("{LIB}draw @plot:geom:box(10,6,[2,2,2,2,2],'warm');draw @plot:geom:violin(10,[0,2,4],[0,2,0],'accent');")).unwrap();
}
#[test]
fn errors_cannot_silently_remove_a_sample_or_change_normalization() {
    for expr in [
        "bin_counts([1],[0])",
        "bin_counts([0],[0,0])",
        "bin_counts([0],[1,2])",
        "bin_counts([3],[0,2])",
        "bin_counts([null],[0,2])",
        "bin_counts([1],[0,2],[],[0,2])",
        "bin_counts([],[0,2],[],[0,1,0])",
        "bin_counts([],range(0,501),[],range(0,501))",
        "@plot:stat:bin_density([],[0,1])",
        "@plot:geom:tiles([[1,2]],[0,1],[0,2])",
        "@plot:stat:smooth_grid([[1],[0,1]])",
        "@plot:stat:kde([],[1],1)",
        "@plot:stat:kde([1],[],1)",
        "@plot:stat:kde([1],[0,0],1)",
        "@plot:stat:kde([1],[1],0)",
        "@plot:stat:kde([1],[1],1e-320)",
        "@plot:stat:kde(range(0,5000),range(0,5000),2)",
        "@plot:stat:five([])",
        "@plot:stat:five([1,null])",
        "@plot:geom:box(1,2,[1,3,2,3,4],'warm')",
        "@plot:geom:violin(1,[0,1],[0,0],'warm')",
        "@plot:geom:violin(1,[1,0],[1,1],'warm')",
        "@plot:geom:violin(1,[0,1],[1,-1],'warm')",
        "@plot:geom:violin(1,[0,1],[1],'warm')",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn computations_across_imports_and_bindings_share_a_budget() {
    let s = "range(0,301) as @e;bin_counts([],@e,[],@e) as @first;bin_counts([],range(0,102),[],range(0,102))";
    assert!(
        execute(s)
            .unwrap_err()
            .iter()
            .any(|d| d.msg.contains("100000"))
    );
    let s = "import('plot.hxs') as @plot; range(0,3000) as @a; @plot:stat:kde(@a,@a,1) as @x; gaussian_kde(@a,range(0,400),2)";
    assert!(
        execute(s)
            .unwrap_err()
            .iter()
            .any(|d| d.msg.contains("10000000"))
    );
    check("bin_counts([0],[-1e308,0,1e308])==[0,1]");
    check(
        "@plot:stat:smooth_grid([[0,0,0],[0,1,0],[0,0,0]])==[[1/16,1/8,1/16],[1/8,1/4,1/8],[1/16,1/8,1/16]]",
    );
}

#[test]
fn integer_samples_and_edges_keep_their_units_past_the_float_mantissa() {
    for s in [
        "9007199254740992 as @b; bin_counts([@b+3,@b+4,@b+8],[@b,@b+4,@b+8])==[1,2]",
        "9007199254740992 as @b; bin_counts([@b,@b+1],[@b,@b+1,@b+2])==[1,1]",
        "9007199254740992 as @b; bin_counts([@b+3],[float(@b),float(@b+4),@b+8])==[1,0]",
        "9007199254740992 as @b; bin_counts([float(@b)],[@b,@b+1,@b+2])==[1,0]",
        "9007199254740992 as @b; bin_counts([@b+1,@b+3],[@b,@b+2,@b+4],[-@b-5,-@b-3],[-@b-7,-@b-4,-@b])==[[1,0],[0,1]]",
        "9007199254740992 as @b; @plot:stat:bin_density([@b,@b+1],[@b,@b+1,@b+3]) as @d; @d:y==[0.5,0.25]",
        "bin_counts([9223372036854775807],[0,9223372036854775807,9223372036854775808.0])==[0,1]",
    ] {
        check(s);
    }
    for s in [
        "bin_counts([@b,@b+9],[@b,@b+4,@b+8])",
        "bin_counts([0,0],[0,1],[-@b,-@b-9],[-@b-8,-@b])",
    ] {
        let errors = execute(&format!("9007199254740992 as @b;{s}")).unwrap_err();
        assert!(
            errors[0].msg.contains("outside bin edges at row 2"),
            "{errors:?}"
        );
    }
}

#[test]
fn density_uses_the_same_width_as_the_mixed_integer_and_float_bin_edges() {
    for s in [
        "9007199254740992 as @b; @plot:stat:bin_density([@b+1],[@b+1,float(@b+4)]) as @d; @d:y==[1/3]",
        "9007199254740992 as @b; @plot:stat:bin_density([@b],[float(@b),@b+1]) as @d; @d:y==[1]",
        "9007199254740992 as @b; @plot:stat:bin_density([-@b-5],[-@b-5,float(-@b-2)]) as @d; @d:y==[1/3]",
        "9223372036854775807 as @b; @plot:stat:bin_density([@b],[@b,9223372036854775808.0]) as @d; @d:y==[1]",
        "9223372036854775807 as @b; @plot:stat:bin_density([0],[-@b,@b]) as @d; @d:y==[1/18446744073709551616.0]",
    ] {
        check(s);
    }
}

#[test]
fn box_whiskers_cannot_pass_the_hinges() {
    for s in [
        "9007199254740992.0 as @b; @plot:stat:boxplot([@b,@b,@b+2,@b+14]) as @q; @q:outliers==[@b+14]",
        "9007199254740992.0 as @b; @plot:stat:boxplot([0.5,@b,@b,@b,@b+2,@b+4]) as @q; @q:outliers==[0.5,@b+4] and last(@q:five)==@b+2",
        "@plot:stat:boxplot([880,880,880,860]) as @q; @q:five==[875,875,880,880,880] and @q:outliers==[860]",
        "@plot:stat:boxplot([890,810,810,820]) as @q; @q:five==[810,810,815,837.5,837.5] and @q:outliers==[890]",
        "@plot:stat:boxplot([1,2,3,20]) as @q; @q:five==[1,1.75,2.5,7.25,7.25] and @q:outliers==[20]",
        "@plot:stat:boxplot([0,17,18,19]) as @q; @q:five==[12.75,12.75,17.5,18.25,19] and @q:outliers==[0]",
        "@plot:stat:boxplot([1,1,2,2,3,3,20,20]) as @q; @q:five==[1,1.75,2.5,7.25,7.25] and @q:outliers==[20,20]",
        "@plot:stat:five([1,2,3,20])==[1,1.75,2.5,7.25,20]",
        "@plot:stat:boxplot([880,880,880,860]) as @q; @q:five==[875,875,880,880,880] and @q:outliers==[860]",
        "@plot:stat:boxplot([890,810,810,820]) as @q; @q:five==[810,810,815,837.5,837.5] and @q:outliers==[890]",
    ] {
        check(s);
    }
    compile(&format!("{LIB}
        @plot:stat:boxplot([1,2,3,20]) as @b;
        draw @plot:geom:box(30,18,map(@b:five,v=>6*@v),'accent');
        @plot:layout:raincloud([20,20,20,180],map(range(0,56),i=>4*@i),12,3600,9,27) as @r;
        draw @plot:geom:box(100,14,@r:five,'warm');
        each @r:points as [@x,@y] {{draw circle([140+@x,@y],4);}}")).unwrap();
    assert!(
        compile(&format!(
            "{LIB}draw @plot:geom:box(10,6,[1,1.75,2.5,7.25,3],'warm');"
        ))
        .is_err()
    );
}

#[test]
fn fences_use_original_integer_offsets_before_rounding_absolute_quartiles() {
    for base in [
        "9007199254740992",
        "-9007199254740992",
        "9223372036854775799",
        "-9223372036854775807",
    ] {
        for (xs, outliers) in [
            ("[1]", "[]"),
            ("[1,1,1,1,1]", "[]"),
            ("[0,1,1,1,2]", "[0,2]"),
            ("[0,1,2,3,7]", "[7]"),
            ("[0,1,2,3,6]", "[]"),
            ("[1,3]", "[]"),
            ("[0,0,0,1,8]", "[8]"),
            ("[1,1,1,8]", "[8]"),
        ] {
            check(&format!(
                "{base} as @b;map({xs},v=>@b+@v) as @a;
                @plot:stat:boxplot(@a) as @q;
                @q:outliers==map({outliers},v=>@b+@v)
                    and all([@q:five,@plot:stat:five(@a)],vs=>
                        first(@vs)>=first(@a) and last(@vs)<=last(@a)
                        and all(window(@vs,2),([l,r])=>@l<=@r))"
            ));
        }
    }
    for s in [
        "@plot:stat:boxplot([9007199254740992.0,9007199254740993,9007199254740993,9007199254740993,9007199254740994.0]) as @q;@q:outliers==[9007199254740992,9007199254740994]",
        "@plot:stat:boxplot([9223372036854775806,9223372036854775807,9223372036854775807,9223372036854775807]) as @q;@q:outliers==[9223372036854775806]",
        "@plot:stat:quantile([9007199254740992,9007199254740994],0.5)==9007199254740993",
        "@plot:stat:quantile([9007199254740992.0,9007199254740994],0.5)==9007199254740993",
        "@plot:stat:quantile([-9007199254740994,-9007199254740992.0],0.5)==-9007199254740993",
        "@plot:stat:quantile([-9223372036854775807,9223372036854775805],0.5)==-1",
        "@plot:stat:boxplot([1e100,1e100,1e100,1e100,1e100]) as @q; @q:outliers==[]",
        "@plot:stat:boxplot([-1e308,-1e308,1e308,1e308]) as @q; @q:outliers==[]",
        "@plot:stat:boxplot([-9223372036854775807,9223372036854775807]) as @q;@q:outliers==[] and item(@q:five,2)==0",
    ] {
        check(s);
    }
}

#[test]
fn close_floating_observations_use_their_original_distance_for_fences() {
    for s in [
        "@plot:stat:boxplot([1e100,1e100,1e100,1.0000000000000002e100]) as @b;
            @b:outliers==[1.0000000000000002e100]",
        "@plot:stat:boxplot([1.0,1.0,1.0,1.0000000000000002]) as @b;
            @b:outliers==[1.0000000000000002]",
        "@plot:stat:boxplot([-1.0000000000000002,-1.0,-1.0,-1.0]) as @b;
            @b:outliers==[-1.0000000000000002]",
    ] {
        check(s);
    }
}

#[test]
fn density_recovers_representable_tails_after_scaling() {
    for s in [
        "first(@plot:stat:kde([0],[4e-299],1e-300)) as @p; abs(@p/1.4632702508383032e-48-1)<1e-12",
        "first(gaussian_kde([0,0,0],[4e-299],1e-300)) as @p; abs(@p/1.4632702508383032e-48-1)<1e-12",
        "first(gaussian_kde([0],[1],1e-300))==0",
        "first(gaussian_kde([0],[0],1e308)) as @p; abs(@p*1e308-0.3989422804014327)<1e-14",
        "first(gaussian_kde([-1e308],[1e308],1e308)) as @p; abs(@p*1e308-0.05399096651318806)<1e-14",
        // Each contribution rounded separately would disappear after division by n.
        "first(first(gaussian_kde(range(0,100),[0],1e161,range(0,100),[0],1e161)))>0",
    ] {
        check(s)
    }
    let ds = execute("gaussian_kde([0],[0],1e-310)").unwrap_err();
    assert!(ds[0].msg.contains("Non-finite density"), "{ds:?}");
}

#[test]
fn density_uses_the_original_offsets_and_grid_order_in_both_dimensions() {
    for s in [
        "first(gaussian_kde([@b,@b+1],[@b],1)) as @d; abs(@d-0.32045650246028806)<1e-14",
        "gaussian_kde([@b+1],[float(@b),@b+1,@b+2],1)==gaussian_kde([1],[0,1,2],1)",
        "gaussian_kde([float(@b)],[@b+1],1)==gaussian_kde([0],[1],1)",
        "gaussian_kde([@b,@b+1],[@b,@b+1],1,[-@b-1,-@b],[-@b-1,-@b],2)==gaussian_kde([0,1],[0,1],1,[-1,0],[-1,0],2)",
    ] {
        check(&format!("9007199254740992 as @b; {s}"));
    }
    for s in ["[@b+1,float(@b)]", "[@b,float(@b)]"] {
        let ds = execute(&format!("9007199254740992 as @b; gaussian_kde([0],{s},1)"))
            .unwrap_err();
        assert!(ds[0].msg.contains("increase at row 2"), "{ds:?}");
    }
}
