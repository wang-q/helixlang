//! Validate source tokens before expansion. Template-only operations stay private.
use std::{collections::HashSet, sync::LazyLock};

static COMMANDS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    include_str!("commands.txt")
        .split_ascii_whitespace()
        .collect()
});

pub(crate) fn check(latex: &str) -> Result<(), String> {
    let mut lexer = crate::Lexer::new(latex);
    let mut envs = Vec::new();
    loop {
        let token = lexer.next_span();
        if token.is_eof {
            break;
        }
        let Some(command) = token.text.strip_prefix('\\') else {
            continue;
        };
        match command {
            "begin" | "end" if COMMANDS.contains(command) => {
                let Some((name, _)) = latex[token.loc.end..]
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
            }
            "\\" if !envs.is_empty() => {}
            "cr" | "\\" => {
                return Err("Formulas cannot contain line breaks here; use `\\\\` inside a matrix, `cases` or `aligned`".into());
            }
            " " | "!" | "," | ":" | ";" | ">" | "#" | "$" | "%" | "&" | "_" | "{"
            | "}" | "|" => {}
            name if COMMANDS.contains(name) => {}
            _ => {
                return Err(format!(
                    "Undefined control sequence at position {}: `{}` is not allowed in a formula",
                    token.loc.start, token.text
                ));
            }
        }
    }
    if let Some(name) = envs.last() {
        return Err(format!("Unclosed formula environment `{name}`"));
    }
    Ok(())
}

#[test]
fn public_names_resolve_to_math_operations() {
    for name in COMMANDS.iter() {
        let word = format!("\\{name}");
        assert!(
            crate::functions::FUNCTIONS.contains_key(word.as_str())
                || crate::macro_expander::BUILTINS.contains_key(word.as_str())
                || crate::symbols::get_math_symbol(&word).is_some()
                || matches!(*name, "limits" | "nolimits"),
            "{word}"
        );
    }
}

#[test]
fn substack_uses_a_single_internal_column() {
    crate::parse(r"\sum_{\substack{i}}").unwrap();
    crate::parse(r"\begin{matrix}\substack{x\\y}\end{matrix}").unwrap();
    assert!(crate::parse(r"\substack{x&y}").is_err());
    assert!(crate::parse(r"\begin{subarray}{c}x\end{subarray}").is_err());
}
