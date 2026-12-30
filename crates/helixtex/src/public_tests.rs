use crate::parse;

#[test]
fn only_math_commands_are_public() {
    for command in [
        r"\TeX",
        r"\LaTeX",
        r"\KaTeX",
        r"\verb|x|",
        r"\message{x}",
        r"\errmessage{x}",
        r"\noexpand\alpha",
        r"\@ifstar{x}{y}",
        r"\@firstoftwo{x}{y}",
        r"\html@mathml{x}{y}",
        r"\TextOrMath{x}{y}",
        r"\char65",
        r"\textmd{x}",
        r"\sixptsize x",
        r"\copyright",
        r"\unknown",
        r"\relax",
        r"\tmspace{+}{3mu}{1em}",
    ] {
        let err = parse(command).expect_err(command);
        assert!(err.contains("not allowed in a formula"), "{command}: {err}");
    }
}
#[test]
fn commands_follow_lexer_boundaries() {
    parse("x % \\color{red}\n+ \\textstyle y").unwrap();
    parse(r"\% + \frac{\alpha}{\sqrt{2}}").unwrap();
    for bad in [
        r"\alphaExtra",
        r"\alpha@internal",
        r"\frac{1}{\message{x}}",
        r"\%\unknown",
        r"\textstyle\text{x}",
    ] {
        assert!(
            parse(bad).unwrap_err().contains("not allowed in a formula"),
            "{bad}"
        );
    }
}

#[test]
fn removed_commands_have_no_handlers() {
    let removed = r"color textcolor colorbox fcolorbox blue orange pink red green gray purple text
textbf textrm textit textsf texttt textnormal huge Huge LARGE Large large normalsize
small footnotesize scriptsize tiny hspace hfill hskip kern mkern mskip raisebox rule
fbox hbox boxed newline tag htmlStyle htmlClass htmlData htmlId href url def gdef
edef xdef let global long futurelet newcommand renewcommand providecommand smash
mathllap mathrlap mathclap llap rlap clap TeX KaTeX LaTeX char message errmessage
noexpand @ifstar @firstoftwo html@mathml TextOrMath emph textmd textup textsl textsc
textcircled sixptsize tmspace verb copyright nuclide phasegap ce pu tripledash sout rm bf it tt sf cal heartsuit";
    for name in removed.split_whitespace() {
        let word = format!("\\{name}");
        assert!(
            !crate::functions::FUNCTIONS.contains_key(word.as_str()),
            "{word}"
        );
        assert!(
            !crate::macro_expander::BUILTINS.contains_key(word.as_str()),
            "{word}"
        );
        assert!(crate::symbols::get_math_symbol(&word).is_none(), "{word}");
        assert!(
            parse(&word)
                .unwrap_err()
                .contains("not allowed in a formula"),
            "{word}"
        );
    }
}

#[test]
fn built_in_templates_only_use_available_operations() {
    use crate::macro_expander::{BUILTINS, MacroDefinition};
    let mut failures = Vec::new();
    for (&name, def) in BUILTINS.iter() {
        let MacroDefinition::Text(template) = def else {
            continue;
        };
        if matches!(name, r"\set" | r"\Set" | r"\Braket") {
            parse(&format!("{name}{{x|y}}")).unwrap();
            continue;
        }
        assert!(!template.contains("#3"), "{name}");
        let mut input = name.to_string();
        for n in 1..=2 {
            if template.contains(&format!("#{n}")) {
                input.push_str("{x}");
            }
        }
        if let Err(e) = crate::parser::parse(&input) {
            failures.push((input, e));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn template_helpers_cannot_be_called_from_input() {
    for name in [
        r"\@not",
        r"\@cdots",
        r"\bra@ket",
        r"\operatorname@",
        r"\DOTSB",
        r"\allowbreak",
        r"\nobreak",
    ] {
        assert!(
            parse(name)
                .unwrap_err()
                .contains("not allowed in a formula"),
            "{name}"
        );
    }
    for formula in [
        r"\leftscripts{i}{j}T_k",
        r"a\ne b",
        r"\notin",
        r"\cdots",
        r"\operatorname*{argmax}_{x}",
        r"\pmod{7}",
        r"\sum\limits_{i=1}^n i",
    ] {
        parse(formula).unwrap_or_else(|e| panic!("{formula}: {e}"));
    }
}
