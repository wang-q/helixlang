/// Commands that would reach outside the box: colour, size, box construction
/// and page-break control belong to the figure, not to the formula.
const FORBIDDEN: &[&str] = &[
    "\\color",
    "\\textcolor",
    "\\colorbox",
    "\\fcolorbox",
    "\\blue",
    "\\orange",
    "\\pink",
    "\\red",
    "\\green",
    "\\gray",
    "\\purple",
    "\\text",
    "\\textbf",
    "\\textrm",
    "\\textit",
    "\\textsf",
    "\\texttt",
    "\\textnormal",
    "\\huge",
    "\\Huge",
    "\\LARGE",
    "\\Large",
    "\\large",
    "\\normalsize",
    "\\small",
    "\\footnotesize",
    "\\scriptsize",
    "\\tiny",
    "\\hspace",
    "\\hfill",
    "\\hskip",
    "\\kern",
    "\\mkern",
    "\\mskip",
    "\\raisebox",
    "\\rule",
    "\\fbox",
    "\\hbox",
    "\\boxed",
    "\\newline",
    "\\tag",
    "\\htmlStyle",
    "\\htmlClass",
    "\\htmlData",
    "\\htmlId",
    "\\href",
    "\\url",
    "\\def",
    "\\gdef",
    "\\edef",
    "\\xdef",
    "\\let",
    "\\global",
    "\\long",
    "\\futurelet",
    "\\newcommand",
    "\\renewcommand",
    "\\providecommand",
    "\\smash",
    "\\mathllap",
    "\\mathrlap",
    "\\mathclap",
    "\\llap",
    "\\rlap",
    "\\clap",
];

pub(crate) fn check(latex: &str) -> Result<(), String> {
    for &word in FORBIDDEN {
        for (at, _) in latex.match_indices(word) {
            let after = latex[at + word.len()..].chars().next();
            if after.is_some_and(|c| c.is_alphabetic()) {
                continue;
            }
            return Err(format!(
                "`{word}` is not allowed in a formula; it changes the surrounding box (use `color` for color and `size` for size)"
            ));
        }
    }
    // The engine checks environment syntax. Track scope here so a row
    // separator cannot introduce an extra line outside the formula box.
    let mut rest = latex;
    let mut envs = Vec::new();
    while let Some(at) = rest.find(['\\', '%']) {
        if rest.as_bytes()[at] == b'%' {
            rest = rest[at..].split_once('\n').map_or("", |(_, tail)| tail);
            continue;
        }
        rest = &rest[at + 1..];
        let end = rest
            .find(|c: char| !c.is_alphabetic())
            .unwrap_or(rest.len());
        let command = &rest[..end];
        rest = &rest[end..];
        match command {
            "begin" | "end" => {
                let Some((name, tail)) = rest
                    .trim_start()
                    .strip_prefix('{')
                    .and_then(|s| s.split_once('}'))
                else {
                    return Err(format!(
                        "Expected an environment name after `\\{command}`"
                    ));
                };
                if !crate::environments::ENVIRONMENTS.contains_key(name) {
                    return Err(format!(
                        "`{name}` environment is not supported in formulas"
                    ));
                }
                if command == "begin" {
                    envs.push(name);
                } else if envs.pop() != Some(name) {
                    return Err(format!("Mismatched formula environment `{name}`"));
                }
                rest = tail;
            }
            "cr" | ""
                if command == "cr" || (rest.starts_with('\\') && envs.is_empty()) =>
            {
                return Err("Formulas cannot contain line breaks here; use `\\\\` inside a matrix, `cases` or `aligned`".into());
            }
            "" => {
                if let Some(c) = rest.chars().next() {
                    rest = &rest[c.len_utf8()..];
                }
            }
            _ => {}
        }
    }
    if let Some(name) = envs.last() {
        return Err(format!("Unclosed formula environment `{name}`"));
    }
    Ok(())
}

#[test]
fn forbidden_commands_are_not_registered() {
    for word in FORBIDDEN {
        assert!(!crate::functions::FUNCTIONS.contains_key(word), "{word}");
        assert!(
            !crate::macro_expander::BUILTINS.contains_key(word),
            "{word}"
        );
        assert!(crate::parser::parse(word).is_err(), "{word}");
        assert!(check(word).is_err());
    }
}

#[test]
fn substack_uses_a_single_internal_column() {
    crate::parse(r"\sum_{\substack{i}}").unwrap();
    crate::parse(r"\begin{matrix}\substack{x\\y}\end{matrix}").unwrap();
    assert!(crate::parse(r"\substack{x&y}").is_err());
    assert!(crate::parse(r"\begin{subarray}{c}x\end{subarray}").is_err());
}

#[test]
fn spacing_requires_a_number_before_the_unit() {
    crate::parse(r"a\tmspace{+}{3mu}{.1667em}b").unwrap();
    let err = crate::parse(r"\tmspace{x}{y}{z}").unwrap_err();
    assert!(err.contains("Invalid size: 'x'"), "{err}");
}
