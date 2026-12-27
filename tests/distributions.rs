//! Check statistical values before rendering, including empty bins and ties.
use helixlang::{compile, execute};
const LIB: &str = "import('bins.hxs') as @b;import('distributions.hxs') as @d;";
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
        "@b:histogram([0,1,1,3,5.5],[0,1,3,6]) as @g; [@g:x,@g:upper,@g:y]==[[0,1,3],[1,3,6],[1,2,2]]",
        "@b:density([0,1,1,3,5.5],[0,1,3,6]) as @g; @g:y==[0.2,0.2,2/15]",
        "@b:tiles([[1,1],[0,3]],[0,1,3],[0,2,4]) as @t; [@t:x,@t:upper,@t:low,@t:high,@t:tone]==[[0,1,0,1],[1,3,1,3],[0,0,2,2],[2,2,4,4],[1,1,0,3]]",
        "@b:smooth([[1,0,0],[0,0,0],[0,0,0]]) as @a;abs(sum(map(@a,r=>sum(@r)))-1)<1e-10 and last(last(@a))==0 and last(first(@a))==0",
        "@b:smooth([[1]])==[[1]]",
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
        "abs(first(@d:kde([0],[0],1))-0.3989422804014327)<1e-12",
        "@d:kde([-1,1],[-2,0,2],1) as @a; first(@a)==last(@a) and @a==@d:kde([-1,1,-1,1],[-2,0,2],1)",
        "map(range(-800,801),i=>@i/100) as @x; @d:kde([0],@x,1) as @p; abs((sum(@p)-first(@p))/100-1)<1e-10",
        "first(@d:kde([1,1],[1],2))*2==first(@d:kde([0],[0],1))",
    ] {
        check(s);
    }
}
#[test]
fn quantile_interpolation_and_inclusive_fences() {
    for s in [
        "@d:five([5])==[5,5,5,5,5]",
        "@d:five([4,1,2,3])==[1,1.75,2.5,3.25,4]",
        "@d:boxplot([1,2,2,3,12]) as @q;@q:five==[1,2,2,3,3] and @q:outliers==[12]",
        "@d:boxplot([-3,0,1,2,5]) as @q;@q:outliers==[] and @q:five==[-3,0,1,2,5]",
        "@d:boxplot([0,0,0,0,0,0,0,9,9]) as @q;@q:outliers==[9,9] and @q:five==[0,0,0,0,0]",
    ] {
        check(s);
    }
    compile(&format!("{LIB}draw @d:box(10,6,[2,2,2,2,2],'warm');draw @d:violin(10,[0,2,4],[0,2,0],'accent');")).unwrap();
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
        "@b:density([],[0,1])",
        "@b:tiles([[1,2]],[0,1],[0,2])",
        "@b:smooth([[1],[0,1]])",
        "@d:kde([],[1],1)",
        "@d:kde([1],[],1)",
        "@d:kde([1],[0,0],1)",
        "@d:kde([1],[1],0)",
        "@d:kde([1],[1],1e-320)",
        "@d:kde(range(0,5000),range(0,5000),2)",
        "@d:five([])",
        "@d:five([1,null])",
        "@d:box(1,2,[1,3,2,3,4],'warm')",
        "@d:violin(1,[0,1],[0,0],'warm')",
        "@d:violin(1,[1,0],[1,1],'warm')",
        "@d:violin(1,[0,1],[1,-1],'warm')",
        "@d:violin(1,[0,1],[1],'warm')",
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
    let s = "import('distributions.hxs') as @d; range(0,3000) as @a; @d:kde(@a,@a,1) as @x; gaussian_kde(@a,range(0,400),2)";
    assert!(
        execute(s)
            .unwrap_err()
            .iter()
            .any(|d| d.msg.contains("10000000"))
    );
    check("bin_counts([0],[-1e308,0,1e308])==[0,1]");
    check(
        "@b:smooth([[0,0,0],[0,1,0],[0,0,0]])==[[1/16,1/8,1/16],[1/8,1/4,1/8],[1/16,1/8,1/16]]",
    );
}
