use super::*;

#[test]
fn declarations_drive_the_expansion() {
    let package = r"
    \ProvidesPackage{demo}
    \ExplSyntaxOn
    \tl_new:N \l_value_tl
    \cs_new_protected:Npn \demo #1
      {
        \group_begin:
        \tl_set:Nn \l_value_tl {#1}
        \str_if_eq:VnTF \l_value_tl {A}
          { \tl_put_right:Nn \l_value_tl {+1} }
          { \tl_set:Nn \l_value_tl {y} }
        \tl_use:N \l_value_tl
        \group_end:
      }
    \ExplSyntaxOff";
    for (program, expected) in [
        (package.to_string(), "A+1"),
        (package.replace("+1", "+2"), "A+2"),
    ] {
        let program = Program::load(&program).unwrap();
        assert_eq!(program.run(r"\demo{A}").unwrap(), expected);
        assert_eq!(program.run(r"\demo{B}").unwrap(), "y");
    }
}

#[test]
fn token_lookahead_and_delimited_parameters_run_inside_a_group() {
    let program = Program::load(
        r"
        \ExplSyntaxOn
        \cs_new_protected:Npn \loop: {
          \peek_meaning_remove:NTF \q_recursion_stop
          {}
          {\peek_charcode_remove:NTF + {- \loop:} {\next:n}}
        }
        \cs_new_protected:Npn \next:n #1 {#1 \loop:}
        \cs_new_protected:Npn \wrapper #1$ {\loop: #1 \q_recursion_stop}
        \ExplSyntaxOff",
    )
    .unwrap();
    assert_eq!(program.run(r"\wrapper a+b+c$").unwrap(), "a-b-c");
}

#[test]
fn a_selected_branch_keeps_the_trigger_and_the_arguments_separate() {
    let program = Program::load(
        r"
        \ExplSyntaxOn
        \def\emit#1{!#1}
        \def\select#1{
          \str_case:VnF \l_key {{Y}{\emit{#1}}}{#1}
        }
        \def\demo#1{
          \peek_charcode_remove:NTF ?
            {\tl_set:Nn \l_key {Y}\select{#1}}
            {\tl_set:Nn \l_key {N}\select{#1}}
        }
        \ExplSyntaxOff",
    )
    .unwrap();
    let input = r"\demo{α}?\demo{β}.";
    let mut machine = Machine::new(&program, Fuel::default());
    machine
        .execute(Reader::input(input, 0).list(0).unwrap())
        .unwrap();
    assert_eq!(string(&machine.output), "!αβ.");
    for (token, expected) in machine.output.iter().zip(["?", "α", "β", "."]) {
        let loc = token.origin.span().unwrap();
        assert_eq!(&input[loc.start..loc.end], expected);
    }
}

#[test]
fn changing_a_bundled_rule_changes_the_result() {
    let source = SOURCE;
    let changed = source.replacen("{ yields }", "{ yieldsLeft }", 1);
    for (rules, arrow) in [(source, r"\xrightarrow"), (&changed, r"\xleftarrow")] {
        let program = bundled(rules).unwrap();
        let expanded = program.run(r"\ce{A -> B}").unwrap();
        assert!(expanded.contains(arrow), "{expanded}");
    }
}

#[test]
fn register_assignments_respect_scope_and_variants() {
    let program = Program::load(
        r"
    \ExplSyntaxOn
    \bool_new:N \g_flag
    \tl_new:N \l_word
    \tl_set:Nn \l_word {A}
    \cs_new_protected:Npn \emit:n #1 { (#1) }
    \cs_generate_variant:Nn \emit:n {V}
    \cs_new_protected:Npn \demo {
       \group_begin:
       \tl_put_right:Nn \l_word {B}
       \bool_gset:Nn \g_flag { ! \tl_if_empty_p:N \l_word }
       \emit:V \l_word
       \group_end:
       \bool_if:NT \g_flag { \emit:V \l_word }
    }
    \ExplSyntaxOff
    \newcommand*\opt[2][x]{#1+#2}
    \def\delim#1,#2;{#2/#1}
    ",
    )
    .unwrap();
    assert_eq!(program.run(r"\demo").unwrap(), "(AB)(A)");
    assert_eq!(
        program.run(r"\opt{y}\opt[z]{w}\delim a,b;").unwrap(),
        "x+yz+wb/a"
    );
    assert!(program.run(r"\delim a,b").is_err());
}

#[test]
fn token_patterns_preserve_control_tokens_groups_and_captures() {
    let program = Program::load(
        r"
    \ExplSyntaxOn
    \tl_new:N \l_data
    \regex_const:Nn \l_expr { \A ([A-Z]{1,3}) ([0-9]+) \Z }
    \cs_new_protected:Npn \demo #1 {
        \tl_set:Nn \l_data {#1}
        \regex_replace_once:NnNTF \l_expr { \2 / \1 } \l_data
           {\tl_use:N \l_data}
           { \regex_match:nnTF { \c{alpha|beta}\cB. [^\cE.]* \cE. } {#1} {Y} {N} }
    }
    \ExplSyntaxOff",
    )
    .unwrap();
    for (input, expected) in [
        ("X12", "12/X"),
        ("ABC3", "3/ABC"),
        ("ABCD4", "N"),
        (r"\alpha{a}", "Y"),
        (r"\beta{}", "Y"),
        (r"\gamma{a}", "N"),
    ] {
        assert_eq!(
            program.run(&format!(r"\demo{{{input}}}")).unwrap(),
            expected
        );
    }
}

#[test]
fn patterns_stop_before_copying_a_large_replacement() {
    let mut fuel = Fuel(128);
    let mut list = characters("ABCDEFGHIJKLMNOP");
    let pattern = Pattern::new(characters("A.+")).unwrap();
    let result = pattern.replace(&mut list, &vec![Tok::cs("0"); 32], true, &mut fuel);
    assert!(result.unwrap_err().message.contains("limit"));
    assert_eq!(string(&list), "ABCDEFGHIJKLMNOP");
}

#[test]
fn declarations_reject_unknown_dependencies_and_bad_parameters() {
    for source in [
        r"\RequirePackage{private}",
        r"\input{local}",
        r"\newcommand{\foo}[10]{#1}",
        r"\newcommand{ab}{x}",
        r"\def\broken#2{X}",
        r"\def\broken#1#1{X}",
        r"\DeclareMathSymbol{\dash}{0}{other}{45}",
        r"\DeclareMathSymbol{\dash}{0}{operators}{1114112}",
        r"\ExplSyntaxOn\keys_set:nn{test}{missing=1}",
        r"\ExplSyntaxOn\keys_define:nn{test}{bad}",
        r"\ExplSyntaxOn\keys_define:nn{test}{bad.unknown:n=1}",
        r"\ExplSyntaxOn\cs_generate_variant:Nn\foo{X}",
        r"\ExplSyntaxOn\cs_generate_variant:Nn\foo:n{X}",
        r"\ExplSyntaxOn\group_begin:",
        r"\ExplSyntaxOn\group_end:",
    ] {
        assert!(Program::load(source).is_err(), "{source}");
    }
    for body in ["#", "#x", "#2"] {
        let program = Program::load(&format!(r"\def\demo#1{{{body}}}")).unwrap();
        assert!(program.run(r"\demo{a}").is_err(), "{body}");
    }
}

#[test]
fn recursive_macros_stop_at_the_shared_budget() {
    let program = Program::load(r"\def\demo{\demo}").unwrap();
    let mut machine = Machine::new(&program, Fuel(16));
    let error = machine.execute(vec![Tok::cs("demo")]).unwrap_err();
    assert!(error.message.contains("limit"));
}

#[test]
fn the_reader_applies_letter_catcodes_while_reading_definitions() {
    for value in ["{126}", "{ 126 }", " { 126% decimal\n }"] {
        let source = format!(
            r"\ExplSyntaxOn\char_set_catcode_letter:n{value}\def\demo{{a~b}}\ExplSyntaxOff"
        );
        let program = Program::load(&source).unwrap();
        assert_eq!(program.run(r"\demo").unwrap(), "a~b");
    }
    assert!(Program::load(r"\ExplSyntaxOn\char_set_catcode_letter:n{123}").is_err());
}

#[test]
fn pattern_input_counts_both_group_delimiters_in_the_token_limit() {
    let expression = Pattern::new(characters("x")).unwrap();
    let group = Tok::group(vec![Tok::ch('x'); 65_535]);
    let err = expression
        .matches(&[group], &mut Fuel::default())
        .unwrap_err();
    assert!(err.message.contains("limit"));
}

#[test]
fn option_values_and_expansion_variants_do_not_leak_across_groups() {
    let program = Program::load(
        r"
        \PassOptionsToPackage{n=3,word=AB}{demo}
        \ExplSyntaxOn
        \int_new:N \l_n
        \tl_new:N \l_word
        \keys_define:nn {demo} {n.int_set:N=\l_n,word.tl_set:N=\l_word}
        \ProcessKeysPackageOptions{demo}
        \cs_new:Npn \demo {
           \group_begin:
           \tl_put_right:Nn \l_word {C}
           \tl_set:Nx \l_x { \l_word { \exp_not:V \l_word } }
           \int_incr:N \l_n
           \bool_if:nTF { \int_compare_p:n { \l_n > 3 } && ! \tl_if_empty_p:N \l_x }
               { \tl_use:N \l_x } {fail}
           \group_end:
           \int_compare:nT { \l_n = 3 } { \tl_use:N \l_word }
        }
        \ExplSyntaxOff
    ",
    )
    .unwrap();
    assert_eq!(program.run(r"\demo").unwrap(), "ABC{ABC}AB");
}

#[test]
fn invalid_registers_conditionals_and_patterns_fail_instead_of_dropping_text() {
    for (call, diagnostic) in [
        (r"\tl_use:N\missing", "token list"),
        (r"\tl_set:Nx\l_x{\exp_not:V\missing}", "token list"),
        (r"\bool_if:NT\missing{Y}", "boolean register"),
        (r"\int_compare:nT{2}{Y}", "integer comparison"),
        (r"\int_set:Nn\l_x{A}", "integer register"),
        (r"\bool_if:nT{\missing}{Y}", "predicate"),
        (r"\bool_if:nT{\unknown_p:n{x}}{Y}", "predicate"),
        (r"\bool_if:nT{(\int_compare_p:n{1=1}}{Y}", "Unclosed"),
        (r"\bool_if:nT{\int_compare_p:n{1=1}extra}{Y}", "Trailing"),
        (r"\str_case:nnF{a}Z{}", "case table"),
        (r"\str_case:nnF{a}{{X}}{}", "case table"),
        (r"\str_case:nnF{a}{XY}{}", "case value"),
        (r"\regex_const:Nn\broken{[}", "token pattern"),
        (r"\regex_match:NnTF\missing{a}{Y}{N}", "regular expression"),
        (r"\regex_replace_all:nnN{a}{x}\missing", "subject"),
        (r"\peek_charcode:NTF+{Y}{N}", "lookahead"),
        (r"\expandafter\demo\missing", "expandable"),
        (r"\def\demo!{z}", "parameter number"),
    ] {
        let source = format!(r"\ExplSyntaxOn\def\demo{{{call}}}\ExplSyntaxOff");
        let program = Program::load(&source).unwrap();
        let err = program.run(r"\demo").unwrap_err();
        assert!(err.message.contains(diagnostic), "{call}: {err}");
    }
}

#[test]
fn pattern_limits_check_nested_groups_bounds_and_ambiguous_repetition() {
    for expr in [
        "[",
        "(",
        ")",
        "(a){3,2}",
        "(x){65}",
        "(x){3,z}",
        "((((((((((x))))))))))",
        "(a{48}){48}",
        r"[\c{alpha}",
        r"[^\c{alpha}]",
        r"\c",
        r"\R",
    ] {
        let tokens = Reader::input(expr, 0).list(0).unwrap();
        assert!(Pattern::new(tokens).is_err(), "{expr}");
    }
    let pattern = Pattern::new(characters("(A|AA)+B")).unwrap();
    let input = characters(&"A".repeat(300));
    assert!(!pattern.matches(&input, &mut Fuel(12_000)).unwrap());
    assert!(pattern.matches(&input, &mut Fuel(500)).is_err());
}
