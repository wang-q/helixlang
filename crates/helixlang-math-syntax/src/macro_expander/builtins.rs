//! Immutable formula templates. Input cannot define or replace commands.
use super::*;
use std::collections::HashMap;
use std::sync::LazyLock;

pub(crate) static BUILTINS: LazyLock<HashMap<&'static str, MacroDefinition>> =
    LazyLock::new(|| {
        let mut map = HashMap::new();
        let builtins: &[(&str, &str)] = &[
            // ── Active characters ──
            ("~", "\\nobreakspace"),
            // ── Phantoms ──
            ("\\hphantom", "\\smash{\\phantom{#1}}"),
            // ── Negated symbols ──
            ("\\not", "\\mathrel{\\mathrlap\\@not}\\nobreak"),
            ("\\neq", "\\mathrel{\\not=}"),
            ("\\ne", "\\neq"),
            ("\u{2260}", "\\neq"),
            ("\\notin", "\\mathrel{{\\in}\\mathllap{/\\mskip1mu}}"),
            ("\u{2209}", "\\notin"),
            ("\\notni", "\\not\\ni"),
            ("\u{220C}", "\\notni"),
            // \le and \ge are in the symbol table directly, not macros

            // ── amsmath iff/implies ──
            ("\\iff", "\\DOTSB\\;\\Longleftrightarrow\\;"),
            ("\\implies", "\\DOTSB\\;\\Longrightarrow\\;"),
            ("\\impliedby", "\\DOTSB\\;\\Longleftarrow\\;"),
            // ── Italic Greek capitals ──
            ("\\varGamma", "\\mathit{\\Gamma}"),
            ("\\varDelta", "\\mathit{\\Delta}"),
            ("\\varTheta", "\\mathit{\\Theta}"),
            ("\\varLambda", "\\mathit{\\Lambda}"),
            ("\\varXi", "\\mathit{\\Xi}"),
            ("\\varPi", "\\mathit{\\Pi}"),
            ("\\varSigma", "\\mathit{\\Sigma}"),
            ("\\varUpsilon", "\\mathit{\\Upsilon}"),
            ("\\varPhi", "\\mathit{\\Phi}"),
            ("\\varPsi", "\\mathit{\\Psi}"),
            ("\\varOmega", "\\mathit{\\Omega}"),
            // ── Math spacing ──
            ("\\,", "\\mskip{3mu}"),
            ("\\thinspace", "\\,"),
            ("\\>", "\\mskip{4mu}"),
            ("\\:", "\\mskip{4mu}"),
            ("\\medspace", "\\:"),
            ("\\;", "\\mskip{5mu}"),
            ("\\thickspace", "\\;"),
            ("\\!", "\\mskip{-3mu}"),
            ("\\negthinspace", "\\!"),
            ("\\negmedspace", "\\mskip{-4mu}"),
            ("\\negthickspace", "\\mskip{-5mu}"),
            ("\\enspace", "\\kern.5em "),
            ("\\enskip", "\\hskip.5em\\relax"),
            ("\\quad", "\\hskip1em\\relax"),
            ("\\qquad", "\\hskip2em\\relax"),
            // ── imath / jmath ──
            ("\\imath", "\\@imath"),
            ("\\jmath", "\\@jmath"),
            // ── minuso ──
            (
                "\\minuso",
                "\\mathbin{{\\mathrlap{\\mathchoice{\\kern{0.145em}}{\\kern{0.145em}}{\\kern{0.1015em}}{\\kern{0.0725em}}\\circ}{-}}}",
            ),
            // ── mathstrut ──
            ("\\mathstrut", "\\vphantom{(}"),
            // ── Bbbk ──
            ("\\Bbbk", "\\Bbb{k}"),
            // ── substack ──
            ("\\substack", "\\begin{subarray}#1\\end{subarray}"),
            // Fixed left scripts reserve the wider of the two numbers.
            (
                "\\nuclide",
                r"{\vphantom{X}}^{\hphantom{#1}}_{\hphantom{#2}}{\vphantom{X}}^{\smash[t]{\vphantom{2}}\mathllap{#1}}_{\vphantom{2}\mathllap{\smash[t]{#2}}}",
            ),
            ("\\phasegap", r"\mskip2mu "),
            // ── colon ──
            (
                "\\colon",
                "\\nobreak\\mskip2mu\\mathpunct{}\\mathchoice{\\mkern-3mu}{\\mkern-3mu}{}{}{:}\\mskip6mu\\relax",
            ),
            // ── dots ──
            ("\\cdots", "\\@cdots"),
            ("\\dotsb", "\\cdots"),
            ("\\dotsm", "\\cdots"),
            ("\\dotsi", "\\!\\cdots"),
            ("\\dotsx", "\\ldots\\,"),
            ("\\DOTSI", "\\relax"),
            ("\\DOTSB", "\\relax"),
            ("\\DOTSX", "\\relax"),
            // ── negated relations / corners (→ symbol table \@xxx) ──
            ("\\gvertneqq", "\\@gvertneqq"),
            ("\\lvertneqq", "\\@lvertneqq"),
            ("\\ngeqq", "\\@ngeqq"),
            ("\\ngeqslant", "\\@ngeqslant"),
            ("\\nleqq", "\\@nleqq"),
            ("\\nleqslant", "\\@nleqslant"),
            ("\\nshortmid", "\\@nshortmid"),
            ("\\nshortparallel", "\\@nshortparallel"),
            ("\\nsubseteqq", "\\@nsubseteqq"),
            ("\\nsupseteqq", "\\@nsupseteqq"),
            ("\\ulcorner", "\\@ulcorner"),
            ("\\urcorner", "\\@urcorner"),
            ("\\llcorner", "\\@llcorner"),
            ("\\lrcorner", "\\@lrcorner"),
            ("\\varsubsetneq", "\\@varsubsetneq"),
            ("\\varsubsetneqq", "\\@varsubsetneqq"),
            ("\\varsupsetneq", "\\@varsupsetneq"),
            ("\\varsupsetneqq", "\\@varsupsetneqq"),
            // ── delimiters (compose from existing) ──
            ("\\lBrace", "\\mathopen{\\{\\mkern-3.2mu[}"),
            ("\\rBrace", "\\mathclose{]\\mkern-3.2mu\\}}"),
            ("\\llbracket", "\\mathopen{[\\mkern-3.2mu[}"),
            ("\\rrbracket", "\\mathclose{]\\mkern-3.2mu]}"),
            // ── Unicode shorthand aliases ──
            // Mirrors the `defineMacro("\u{...}", "...")` block in
            // KaTeX `src/macros.ts`, so users can paste raw glyphs and
            // get the same expansion as the named macro.
            // Stacked relations (\u2258..\u225F).
            ("\u{2258}", "\\mathrel{\u{E258}}"),
            ("\u{2259}", "\\stackrel{\\scriptscriptstyle\\wedge}{=}"),
            ("\u{225A}", "\\stackrel{\\scriptscriptstyle\\vee}{=}"),
            ("\u{225B}", "\\stackrel{\\scriptstyle\\star}{=}"),
            (
                "\u{225D}",
                "\\stackrel{\\scriptscriptstyle\\mathrm{def}}{=}",
            ),
            ("\u{225E}", "\\mathrel{\u{E25E}}"),
            ("\u{225F}", "\\stackrel{\\scriptscriptstyle?}{=}"),
            // Misc relations / corners / punctuation.
            ("\u{27C2}", "\\perp"),
            ("\u{203C}", "\\mathclose{!\\mkern-0.8mu!}"),
            ("\u{231C}", "\\ulcorner"),
            ("\u{231D}", "\\urcorner"),
            ("\u{231E}", "\\llcorner"),
            ("\u{231F}", "\\lrcorner"),
            // Mathtools colon variants (∷ ∹ ≔ ≕ ⩴).
            ("\u{2237}", "\\dblcolon"),
            ("\u{2239}", "\\eqcolon"),
            ("\u{2254}", "\\coloneqq"),
            ("\u{2255}", "\\eqqcolon"),
            ("\u{2A74}", "\\Coloneqq"),
            // stmaryrd brackets.
            ("\u{27E6}", "\\llbracket"),
            ("\u{27E7}", "\\rrbracket"),
            ("\u{2983}", "\\lBrace"),
            ("\u{2984}", "\\rBrace"),
            // Plimsoll.
            ("\u{29B5}", "\\minuso"),
            // ── vdots ──
            ("\\vdots", "{\\varvdots\\rule{0pt}{15pt}}"),
            ("\u{22ee}", "\\vdots"),
            // ── bmod / pod / pmod / mod ──
            (
                "\\bmod",
                "\\mathchoice{\\mskip1mu}{\\mskip1mu}{\\mskip5mu}{\\mskip5mu}\\mathbin{\\mathrm{mod}}\\mathchoice{\\mskip1mu}{\\mskip1mu}{\\mskip5mu}{\\mskip5mu}",
            ),
            (
                "\\pod",
                "\\allowbreak\\mathchoice{\\mkern18mu}{\\mkern8mu}{\\mkern8mu}{\\mkern8mu}(#1)",
            ),
            ("\\pmod", "\\pod{{\\mathrm{mod}}\\mkern6mu#1}"),
            (
                "\\mod",
                "\\allowbreak\\mathchoice{\\mkern18mu}{\\mkern12mu}{\\mkern12mu}{\\mkern12mu}{\\mathrm{mod}}\\,\\,#1",
            ),
            // ── limsup / liminf / etc ──
            ("\\limsup", "\\DOTSB\\operatorname*{lim\\,sup}"),
            ("\\liminf", "\\DOTSB\\operatorname*{lim\\,inf}"),
            ("\\injlim", "\\DOTSB\\operatorname*{inj\\,lim}"),
            ("\\projlim", "\\DOTSB\\operatorname*{proj\\,lim}"),
            (
                "\\varlimsup",
                "\\DOTSB\\operatorname*{\\overline{\\mathrm{lim}}}",
            ),
            (
                "\\varliminf",
                "\\DOTSB\\operatorname*{\\underline{\\mathrm{lim}}}",
            ),
            (
                "\\varinjlim",
                "\\DOTSB\\operatorname*{\\underrightarrow{\\mathrm{lim}}}",
            ),
            (
                "\\varprojlim",
                "\\DOTSB\\operatorname*{\\underleftarrow{\\mathrm{lim}}}",
            ),
            // ── statmath ──
            ("\\argmin", "\\DOTSB\\operatorname*{arg\\,min}"),
            ("\\argmax", "\\DOTSB\\operatorname*{arg\\,max}"),
            ("\\plim", "\\DOTSB\\mathop{\\operatorname{plim}}\\limits"),
            // ── mathtools colon variants ──
            ("\\ordinarycolon", ":"),
            ("\\vcentcolon", "\\mathrel{\\mathop\\ordinarycolon}"),
            (
                "\\dblcolon",
                "\\mathrel{\\vcentcolon\\mathrel{\\mkern-.9mu}\\vcentcolon}",
            ),
            (
                "\\coloneqq",
                "\\mathrel{\\vcentcolon\\mathrel{\\mkern-1.2mu}=}",
            ),
            (
                "\\Coloneqq",
                "\\mathrel{\\dblcolon\\mathrel{\\mkern-1.2mu}=}",
            ),
            (
                "\\coloneq",
                "\\mathrel{\\vcentcolon\\mathrel{\\mkern-1.2mu}\\mathrel{-}}",
            ),
            (
                "\\Coloneq",
                "\\mathrel{\\dblcolon\\mathrel{\\mkern-1.2mu}\\mathrel{-}}",
            ),
            (
                "\\eqqcolon",
                "\\mathrel{=\\mathrel{\\mkern-1.2mu}\\vcentcolon}",
            ),
            (
                "\\Eqqcolon",
                "\\mathrel{=\\mathrel{\\mkern-1.2mu}\\dblcolon}",
            ),
            (
                "\\eqcolon",
                "\\mathrel{\\mathrel{-}\\mathrel{\\mkern-1.2mu}\\vcentcolon}",
            ),
            (
                "\\Eqcolon",
                "\\mathrel{\\mathrel{-}\\mathrel{\\mkern-1.2mu}\\dblcolon}",
            ),
            (
                "\\colonapprox",
                "\\mathrel{\\vcentcolon\\mathrel{\\mkern-1.2mu}\\approx}",
            ),
            (
                "\\Colonapprox",
                "\\mathrel{\\dblcolon\\mathrel{\\mkern-1.2mu}\\approx}",
            ),
            (
                "\\colonsim",
                "\\mathrel{\\vcentcolon\\mathrel{\\mkern-1.2mu}\\sim}",
            ),
            (
                "\\Colonsim",
                "\\mathrel{\\dblcolon\\mathrel{\\mkern-1.2mu}\\sim}",
            ),
            // ── colonequals alternate names ──
            ("\\ratio", "\\vcentcolon"),
            ("\\coloncolon", "\\dblcolon"),
            ("\\colonequals", "\\coloneqq"),
            ("\\coloncolonequals", "\\Coloneqq"),
            ("\\equalscolon", "\\eqqcolon"),
            ("\\equalscoloncolon", "\\Eqqcolon"),
            ("\\colonminus", "\\coloneq"),
            ("\\coloncolonminus", "\\Coloneq"),
            ("\\minuscolon", "\\eqcolon"),
            ("\\minuscoloncolon", "\\Eqcolon"),
            ("\\coloncolonapprox", "\\Colonapprox"),
            ("\\coloncolonsim", "\\Colonsim"),
            (
                "\\simcolon",
                "\\mathrel{\\sim\\mathrel{\\mkern-1.2mu}\\vcentcolon}",
            ),
            (
                "\\simcoloncolon",
                "\\mathrel{\\sim\\mathrel{\\mkern-1.2mu}\\dblcolon}",
            ),
            (
                "\\approxcolon",
                "\\mathrel{\\approx\\mathrel{\\mkern-1.2mu}\\vcentcolon}",
            ),
            (
                "\\approxcoloncolon",
                "\\mathrel{\\approx\\mathrel{\\mkern-1.2mu}\\dblcolon}",
            ),
            // ── braket (string-based) ──
            ("\\bra", "\\mathinner{\\langle{#1}|}"),
            ("\\ket", "\\mathinner{|{#1}\\rangle}"),
            ("\\braket", "\\mathinner{\\langle{#1}\\rangle}"),
            (
                "\\Braket",
                "\\bra@ket{\\left\\langle}{\\,\\middle\\vert\\,}{\\,\\middle\\vert\\,}{\\right\\rangle}",
            ),
            ("\\Bra", "\\left\\langle#1\\right|"),
            ("\\Ket", "\\left|#1\\right\\rangle"),
            // ── texvc (MediaWiki) ──
            ("\\darr", "\\downarrow"),
            ("\\dArr", "\\Downarrow"),
            ("\\Darr", "\\Downarrow"),
            ("\\lang", "\\langle"),
            ("\\rang", "\\rangle"),
            ("\\uarr", "\\uparrow"),
            ("\\uArr", "\\Uparrow"),
            ("\\Uarr", "\\Uparrow"),
            ("\\N", "\\mathbb{N}"),
            ("\\R", "\\mathbb{R}"),
            ("\\Z", "\\mathbb{Z}"),
            ("\\alef", "\\aleph"),
            ("\\alefsym", "\\aleph"),
            ("\\Alpha", "\\mathrm{A}"),
            ("\\Beta", "\\mathrm{B}"),
            ("\\bull", "\\bullet"),
            ("\\Chi", "\\mathrm{X}"),
            ("\\cnums", "\\mathbb{C}"),
            ("\\Complex", "\\mathbb{C}"),
            ("\\Dagger", "\\ddagger"),
            ("\\empty", "\\emptyset"),
            ("\\Epsilon", "\\mathrm{E}"),
            ("\\Eta", "\\mathrm{H}"),
            ("\\exist", "\\exists"),
            ("\\harr", "\\leftrightarrow"),
            ("\\hArr", "\\Leftrightarrow"),
            ("\\Harr", "\\Leftrightarrow"),
            ("\\image", "\\Im"),
            ("\\infin", "\\infty"),
            ("\\Iota", "\\mathrm{I}"),
            ("\\isin", "\\in"),
            ("\\Kappa", "\\mathrm{K}"),
            ("\\larr", "\\leftarrow"),
            ("\\lArr", "\\Leftarrow"),
            ("\\Larr", "\\Leftarrow"),
            ("\\lrarr", "\\leftrightarrow"),
            ("\\lrArr", "\\Leftrightarrow"),
            ("\\Lrarr", "\\Leftrightarrow"),
            ("\\Mu", "\\mathrm{M}"),
            ("\\natnums", "\\mathbb{N}"),
            ("\\Nu", "\\mathrm{N}"),
            ("\\Omicron", "\\mathrm{O}"),
            ("\\plusmn", "\\pm"),
            ("\\rarr", "\\rightarrow"),
            ("\\rArr", "\\Rightarrow"),
            ("\\Rarr", "\\Rightarrow"),
            ("\\real", "\\Re"),
            ("\\reals", "\\mathbb{R}"),
            ("\\Reals", "\\mathbb{R}"),
            ("\\Rho", "\\mathrm{P}"),
            ("\\sdot", "\\cdot"),
            ("\\sub", "\\subset"),
            ("\\sube", "\\subseteq"),
            ("\\supe", "\\supseteq"),
            ("\\Tau", "\\mathrm{T}"),
            ("\\thetasym", "\\vartheta"),
            ("\\weierp", "\\wp"),
            ("\\Zeta", "\\mathrm{Z}"),
            // ── Unicode script letters ──
            ("\u{212C}", "\\mathscr{B}"),
            ("\u{2130}", "\\mathscr{E}"),
            ("\u{2131}", "\\mathscr{F}"),
            ("\u{210B}", "\\mathscr{H}"),
            ("\u{2110}", "\\mathscr{I}"),
            ("\u{2112}", "\\mathscr{L}"),
            ("\u{2133}", "\\mathscr{M}"),
            ("\u{211B}", "\\mathscr{R}"),
            ("\u{212D}", "\\mathfrak{C}"),
            ("\u{210C}", "\\mathfrak{H}"),
            ("\u{2128}", "\\mathfrak{Z}"),
            // ── actuarialangle ──
            ("\\angln", "{\\angl n}"),
            // ── set/Set (braket notation, simplified) ──
            ("\\set", "\\bra@set{\\{\\,}{\\mid}{}{\\,\\}}"),
            (
                "\\Set",
                "\\bra@set{\\left\\{\\:}{\\;\\middle\\vert\\;}{\\;\\middle\\Vert\\;}{\\:\\right\\}}",
            ),
        ];

        for &(name, expansion) in builtins {
            map.insert(name, MacroDefinition::Text(expansion));
        }

        // AMSMath's contextual \dots selection. It expands the following token
        // once before classifying it, matching KaTeX's expandAfterFuture().
        map.insert(
            "\\dots",
            MacroDefinition::Function(
                |me: &mut MacroExpander| -> ParseResult<Vec<Token>> {
                    let _guard = me
                        .depth_budget
                        .enter()
                        .map_err(|_| ParseError::recursion_limit_exceeded())?;
                    me.expand_once(false)?;
                    let next = me.future().text.clone();
                    lex_string_to_stack_tokens(
                        contextual_dots_for(&next),
                        &me.allocation_budget,
                    )
                },
            ),
        );

        // \dotso and \cdots add a thin space before punctuation/right
        // delimiters. \dotsc intentionally excludes a following comma.
        map.insert(
            "\\dotso",
            MacroDefinition::Function(
                |me: &mut MacroExpander| -> ParseResult<Vec<Token>> {
                    let next = me.future().text.clone();
                    let text = if dotso_space_after(&next) {
                        "\\ldots\\,"
                    } else {
                        "\\ldots"
                    };
                    lex_string_to_stack_tokens(text, &me.allocation_budget)
                },
            ),
        );

        map.insert(
            "\\dotsc",
            MacroDefinition::Function(
                |me: &mut MacroExpander| -> ParseResult<Vec<Token>> {
                    let next = me.future().text.clone();
                    let text = if dotsc_space_after(&next) {
                        "\\ldots\\,"
                    } else {
                        "\\ldots"
                    };
                    lex_string_to_stack_tokens(text, &me.allocation_budget)
                },
            ),
        );

        map.insert(
            "\\cdots",
            MacroDefinition::Function(
                |me: &mut MacroExpander| -> ParseResult<Vec<Token>> {
                    let next = me.future().text.clone();
                    let text = if dotso_space_after(&next) {
                        "\\@cdots\\,"
                    } else {
                        "\\@cdots"
                    };
                    lex_string_to_stack_tokens(text, &me.allocation_budget)
                },
            ),
        );

        map.insert(
            "\\operatorname",
            MacroDefinition::Function(|me| {
                let name = if me.future().text == "*" {
                    me.pop_token();
                    "\\operatornamewithlimits"
                } else {
                    "\\operatorname@"
                };
                lex_string_to_stack_tokens(name, &me.allocation_budget)
            }),
        );

        map.insert(
            "\\bra@ket",
            MacroDefinition::Function(|me| me.expand_braket(false)),
        );
        map.insert(
            "\\bra@set",
            MacroDefinition::Function(|me| me.expand_braket(true)),
        );
        map
    });
