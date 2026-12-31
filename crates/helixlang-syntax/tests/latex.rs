//! Check boundaries in evaluated UTF-8 strings before layout.
use helixlang_syntax::latex::{Part, parse};

#[test]
fn a_caption_preserves_the_range_of_each_inline_formula() {
    let s = r"半径 $r$，面积 $\pi r^2$。";
    let f = parse(s).unwrap();
    let formulas: Vec<_> = f
        .parts()
        .iter()
        .filter_map(|p| match p {
            Part::Math(range) => Some(&f.source()[range.clone()]),
            _ => None,
        })
        .collect();
    assert_eq!(formulas, ["r", r"\pi r^2"]);
}

#[test]
fn formulas_own_their_escapes_groups_and_comments() {
    for (s, body) in [
        (r"$\mbox{if $x$}+\$1$", r"\mbox{if $x$}+\$1"),
        (r"\(\frac{\{a\}}{b}\)", r"\frac{\{a\}}{b}"),
        ("$a% $ ignored\n +b$", "a% $ ignored\n +b"),
        (
            r"$\begin{matrix}a&b\\c&d\end{matrix}$",
            r"\begin{matrix}a&b\\c&d\end{matrix}",
        ),
    ] {
        let f = parse(s).unwrap();
        let [Part::Math(range)] = f.parts() else {
            panic!("{f:?}")
        };
        assert_eq!(&f.source()[range.clone()], body);
    }
    for bad in [
        r"\(a$", r"$x\)", r"\($x$\)", r"$$a$$", r"\[a\]", r"$ $", r"$a{b$", r"\(\)",
        r"$a}$",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn text_commands_are_scoped_and_checked_as_whole_names() {
    for good in [
        r"\textbf{area $a$}",
        r"\textit{A\emph{B}C}",
        r"\texttt{\#\$\%\&\_\{\}}",
        r"\textsf{A \textrm{B}}",
        r"\mbox{one two}",
        r"price: \$5~USD",
        "{x% removed\nx} $y$",
    ] {
        parse(good).unwrap_or_else(|e| panic!("{good}: {e:?}"));
    }
    for bad in [
        r"\textbfX{A}",
        r"\textbf@name",
        r"\input{a}",
        r"\newcommand{\a}{b}",
        r"\ce{H}",
        r"\begin{document}",
        r"\textbf",
        r"^",
        "#",
        "&",
        "_",
        r"}",
        r"\",
    ] {
        let source = format!("半径 {bad}");
        let (at, msg) = parse(&source).unwrap_err();
        assert_eq!(at, "半径 ".len(), "{source}: {msg}");
    }
}

#[test]
fn nesting_and_total_work_are_bounded() {
    let nested = format!("{}x{}", r"\textbf{".repeat(80), "}".repeat(80));
    for bad in [nested, "x".repeat(65537), "$x$".repeat(4097)] {
        let (_, msg) = parse(&bad).unwrap_err();
        assert!(msg.contains("limit"), "{msg}");
    }
}

#[test]
fn table_separators_belong_to_the_current_environment() {
    for good in [
        r"\begin{tabular}{|c||l|}\hline A\&B&$x$\\[2pt]\hline C&\\\hline\end{tabular}",
        r"\begin{tabular}[t]{rc} A & \begin{tabular}{lr}1&2\\3&4\end{tabular}\\B&\end{tabular}",
        r"\begin{tabular}{l} $\begin{matrix}1&2\\3&4\end{matrix}$ \end{tabular}",
        "\\begin{tabular}{l % note\nc}X&Y\\end{tabular}",
    ] {
        parse(good).unwrap_or_else(|e| panic!("{good}: {e:?}"));
    }
    for (s, bad) in [
        (r"\begin{tabular}{c}A&B\end{tabular}", "&B"),
        (r"\begin{tabular}{c@{}l}A&B\end{tabular}", "@"),
        (r"\begin{tabular}{c}A\hline B\end{tabular}", r"\hline"),
        (r"\begin{tabular}{c}A\end{matrix}", r"\end"),
        (r"\begin{tabular}{c}A\\[2zz]B\end{tabular}", "2zz"),
        (r"\begin{tabular}{c}\textbf{A&B}\end{tabular}", "&B"),
    ] {
        let (at, msg) = parse(s).unwrap_err();
        assert_eq!(at, s.find(bad).unwrap(), "{s}: {msg}");
    }
    for bad in [
        r"\begin{tabular}{}a\end{tabular}",
        r"\begin{tabular}{l}a",
        r"\begin{tabular}{|}a\end{tabular}",
        r"\begin{tabular}[x]{l}a\end{tabular}",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    let too_many = format!(
        r"\begin{{tabular}}{{{}c}}{}\end{{tabular}}",
        "|".repeat(300),
        r"1\\".repeat(300)
    );
    assert!(parse(&too_many).unwrap_err().1.contains("limit"));
}

#[test]
fn list_items_are_scoped_and_require_a_body() {
    for good in [
        r"\begin{itemize}\item $a$ \item \textbf{B}\end{itemize}",
        r"\begin{enumerate}\item one \begin{itemize}\item nested\end{itemize}\item two\end{enumerate}",
        r"\parbox{8em}{\begin{itemize}\item A\item B\end{itemize}}",
    ] {
        parse(good).unwrap_or_else(|why| panic!("{good}: {why:?}"));
    }
    for bad in [
        r"\item x",
        r"\begin{itemize}outside \item A\end{itemize}",
        r"\begin{itemize}\item A \item \end{itemize}",
        r"\begin{enumerate}\item A\end{itemize}",
        r"\begin{enumerate}\end{enumerate}",
        r"\begin{itemize}\item[foo] A\end{itemize}",
        r"\begin{itemize}\itemize A\end{itemize}",
        r"\begin{itemize}\item A",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn table_rules_belong_to_boundaries_including_the_final_one() {
    let f = parse(
        r"\begin{tabular}{lr}\hline\hline a&\\[1pt]\hline b\\\hline\hline\end{tabular}",
    )
    .unwrap();
    let [Part::Tabular { rows, rules, .. }] = f.parts() else {
        panic!("{f:?}")
    };
    assert_eq!(rules, &[2, 1, 2]);
    assert_eq!(rows[0].cells.len(), 2);
    assert!(rows[0].cells[1].is_empty());
    assert_eq!(rows[0].gap, 0.1);
    assert_eq!(rows[1].cells.len(), 1);
}
