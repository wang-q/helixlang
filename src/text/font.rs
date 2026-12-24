//! A face's own numbers: how wide each character is, and how far the ascent and
//! descent reach.
//!
//! The numbers come from the font bytes the caller hands in — `head` for the
//! units per em, `hhea` for the vertical metrics, `cmap`/`hmtx` for advances —
//! so a figure and the renderer that draws it are measured from the same file.
//! Before this the crate carried a generated table for one face, which only
//! answered for that face and only for the characters someone had remembered
//! to list.
//!
//! Nothing is summarised up front: a lookup parses the face and asks it. Parsing
//! is a zero-copy walk over the tables and the questions are binary searches, so
//! a compile that measures a few thousand characters is still cheaper than a
//! shaper. Widths are the sum of advances, without kerning. The native PDF
//! writer uses those advances too; SVG text is shaped by the viewer, so its
//! natural width can differ. Multi-run labels carry `textLength` to preserve
//! the widths used to position subsequent runs.
//!
//! A character the face has no glyph for is not an error. ASCII falls back to
//! `ASCII_ADVANCE`, everything else to one em — the rule that holds for the
//! ideographs and full-width punctuation a CJK face is set with. [`Font::measured`]
//! says which of the two happened.

use std::fmt;
use std::sync::{Arc, OnceLock};

use ttf_parser::Face as TtfFace;

/// Advance taken for an ASCII character the face has no glyph for, in em.
///
/// A Latin letter is a little over half an em; a face with no glyph for one is
/// being asked about text from somewhere else. Guessing narrow is the safe
/// direction: an ASCII run that comes out short leaves air, where the ideograph
/// default of 1 em would double it.
const ASCII_ADVANCE: f32 = 0.55;

/// The face a figure with no font of its own is measured in.
///
/// Printable ASCII, cut from Noto Sans SC. A CJK
/// character it does not have falls back to one em, which is that face's own
/// width for it, so the built-in face still answers correctly for Chinese text
/// in a `.hxs` rendered by `hxs` alone.
const BUILTIN: &[u8] = include_bytes!("../../assets/fonts/NotoSansSC-ascii.ttf");

/// The same characters, cut at weight 700 — what a `bold` run is measured in
/// when the caller gave no bold face.
///
/// Both cuts come out of one variable font, so this is not a second typeface:
/// it is the same family at a different point on its weight axis, which is what
/// a renderer draws when it is asked for bold and has the family. The numbers
/// matter: bold letters are genuinely wider — 13% over a line of prose, twelve
/// pixels at size 16 — which is enough that a guessed width would put the next
/// colour in the wrong place.
///
/// Noto Sans SC has no leaning cut of its own; the one a `cut("italic")` run falls
/// back to is [`BUILTIN_ITALIC`].
const BUILTIN_BOLD: &[u8] =
    include_bytes!("../../assets/fonts/NotoSansSC-ascii-bold.ttf");

/// The leaning cut: a second typeface, not a slant of the first.
///
/// A CJK family has no italic face, and a slant is not a face. Left to lean the
/// upright one, a browser invents an oblique, resvg quietly sets the run
/// upright, and one `.hxs` gives two pictures — the reader sees whichever
/// renderer they happen to use. So a leaning run changes typeface, the way a
/// Chinese book sets its emphasised words in 楷体 instead of leaning 宋体.
///
/// Arimo Italic is Arial Italic advance for advance — all ninety-five printable
/// characters — so a run laid out from this file is drawn at the width it was
/// laid out at on any machine that has Arial, which is every Windows and macOS
/// one. Chinese characters in a leaning run stay in the upright CJK face: this
/// file has no glyph for them, and an ideograph is one em wherever it is set.
const BUILTIN_ITALIC: &[u8] =
    include_bytes!("../../assets/fonts/Arimo-ascii-italic.ttf");

/// That face at weight 700, the last resort for `cut("bold-italic")`.
const BUILTIN_BOLD_ITALIC: &[u8] =
    include_bytes!("../../assets/fonts/Arimo-ascii-bold-italic.ttf");

/// The serif face, cut the same way: `face("serif")` is measured in this one.
///
/// Noto Serif SC is the same family's other end — a book face beside a screen
/// face — so a figure that names a serif gets the companion of the face it
/// would otherwise have been set in, not an unrelated typeface. It is its own
/// file because the advances are its own: serif letters are narrower than sans
/// ones at the same size, and a run measured in the wrong one lands its
/// neighbours in the wrong place.
const BUILTIN_SERIF: &[u8] = include_bytes!("../../assets/fonts/NotoSerifSC-ascii.ttf");

/// That face at weight 700, for `face("serif")` with `cut("bold")`.
const BUILTIN_SERIF_BOLD: &[u8] =
    include_bytes!("../../assets/fonts/NotoSerifSC-ascii-bold.ttf");

/// The leaning serif: Tinos Italic, which is Times New Roman Italic advance for
/// advance. Same reason as [`BUILTIN_ITALIC`]: a book face that is asked to
/// lean changes to the face designed for it, and stays the width it measured.
const BUILTIN_SERIF_ITALIC: &[u8] =
    include_bytes!("../../assets/fonts/Tinos-ascii-italic.ttf");

/// That face at weight 700, for `face("serif")` with `cut("bold-italic")`.
const BUILTIN_SERIF_BOLD_ITALIC: &[u8] =
    include_bytes!("../../assets/fonts/Tinos-ascii-bold-italic.ttf");

/// A face to measure text in: its bytes plus the vertical metrics.
///
/// A family that publishes its weights as separate files can be carried whole:
/// the bold and leaning faces are optional siblings, and a run's cut picks
/// between them. Cloning shares the bytes; a face never copies a file.
#[derive(Clone)]
pub struct Font {
    bytes: Arc<[u8]>,
    upm: f32,
    ascent: f32,
    descent: f32,
    x_height: f32,
    /// The file the same family ships for `cut("bold")`, when the caller gave one.
    bold: Option<Arc<Font>>,
    /// The file the same family ships for `cut("italic")`, when the caller gave one.
    italic: Option<Arc<Font>>,
    /// The family the name table gives, for a preview to ask the system for.
    family: Option<Arc<str>>,
    /// The OS/2 weight class, 100 to 900 (400 when the table is missing).
    weight: u16,
    /// Whether the face is set leaning.
    leaning: bool,
    /// Whether the bytes are the crate's own embeddings rather than a caller's.
    builtin: bool,
}

impl fmt::Debug for Font {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Font")
            .field("bytes", &self.bytes.len())
            .field("upm", &self.upm)
            .field("ascent", &self.ascent)
            .field("descent", &self.descent)
            .field("x_height", &self.x_height)
            .finish()
    }
}

impl Font {
    pub(crate) fn same_faces(&self, other: &Self) -> bool {
        fn same(a: &Option<Arc<Font>>, b: &Option<Arc<Font>>) -> bool {
            match (a, b) {
                (Some(x), Some(y)) => Arc::ptr_eq(x, y) || x.same_faces(y),
                (None, None) => true,
                _ => false,
            }
        }
        (Arc::ptr_eq(&self.bytes, &other.bytes) || self.bytes == other.bytes)
            && self.builtin == other.builtin
            && same(&self.bold, &other.bold)
            && same(&self.italic, &other.italic)
    }

    /// Reads a TrueType or OpenType face from `bytes`.
    ///
    /// Copies the bytes into a shared buffer and reads vertical metrics and
    /// face metadata. Glyph advances are looked up when a character is measured.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let face = TtfFace::parse(bytes, 0).map_err(|error| error.to_string())?;
        let upm = f32::from(face.units_per_em());
        if upm <= 0.0 {
            return Err("the face has no units per em".to_string());
        }
        Ok(Self {
            bytes: Arc::from(bytes),
            upm,
            ascent: f32::from(face.ascender()) / upm,
            descent: -f32::from(face.descender()) / upm,
            x_height: read_x_height(&face, upm),
            bold: None,
            italic: None,
            family: read_family(&face).map(Arc::from),
            weight: face.weight().to_number(),
            leaning: face.is_italic(),
            builtin: false,
        })
    }

    /// Attaches the face the same family ships for bold text.
    ///
    /// A CJK family usually publishes one file per weight, so "bold" is a
    /// choice the caller makes rather than a point this crate can pick: the
    /// file handed here is what `cut("bold")` is measured and drawn in.
    pub fn with_bold(mut self, bold: Font) -> Self {
        self.bold = Some(Arc::new(bold));
        self
    }

    /// Attaches the face the same family ships for leaning text.
    ///
    /// A CJK family often has no italic and sets emphasis in another typeface
    /// instead (楷体 beside 宋体); this is that file.
    pub fn with_italic(mut self, italic: Font) -> Self {
        self.italic = Some(Arc::new(italic));
        self
    }

    /// The built-in face, for figures and tests that bring no font of their own.
    pub fn builtin() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| embedded(BUILTIN))
    }

    /// [`Font::builtin`] as a shared handle, for a figure's default.
    pub(crate) fn builtin_arc() -> Arc<Font> {
        static FONT: OnceLock<Arc<Font>> = OnceLock::new();
        FONT.get_or_init(|| Arc::new(Font::builtin().clone()))
            .clone()
    }

    /// The built-in face's bold cut, for runs set in `bold`.
    pub fn builtin_bold() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| embedded(BUILTIN_BOLD))
    }

    /// The built-in serif face, for `face("serif")`.
    pub fn builtin_serif() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| embedded(BUILTIN_SERIF))
    }

    /// That face at weight 700.
    pub fn builtin_serif_bold() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| embedded(BUILTIN_SERIF_BOLD))
    }

    /// The leaning cut, for `cut("italic")`.
    pub fn builtin_italic() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| embedded(BUILTIN_ITALIC))
    }

    /// That face at weight 700, the last resort for `cut("bold-italic")`.
    pub fn builtin_bold_italic() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| embedded(BUILTIN_BOLD_ITALIC))
    }

    /// The leaning serif, for `face("serif")` with `cut("italic")`.
    pub fn builtin_serif_italic() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| embedded(BUILTIN_SERIF_ITALIC))
    }

    /// That face at weight 700.
    pub fn builtin_serif_bold_italic() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| embedded(BUILTIN_SERIF_BOLD_ITALIC))
    }

    pub(crate) fn face(&self) -> Option<TtfFace<'_>> {
        TtfFace::parse(&self.bytes, 0).ok()
    }

    /// The face's own file, for a writer that embeds it.
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The family the name table gives, for a preview to ask the system for.
    pub(crate) fn family(&self) -> Option<&str> {
        self.family.as_deref()
    }

    /// The OS/2 weight class, 100 to 900 (400 when the table is missing).
    pub(crate) fn weight(&self) -> u16 {
        self.weight
    }

    /// Whether the face is set leaning.
    pub(crate) fn is_italic(&self) -> bool {
        self.leaning
    }

    /// Whether the bytes came with the crate rather than from the caller.
    pub(crate) fn is_builtin(&self) -> bool {
        self.builtin
    }

    fn glyph_advance(&self, ch: char) -> Option<f32> {
        let face = self.face()?;
        glyph_advance(&face, self.upm, ch)
    }

    /// Advance width of one character, in em.
    ///
    /// The face's own number when it has a glyph; otherwise the ASCII guess or
    /// one em.
    pub fn advance(&self, ch: char) -> f32 {
        match self.glyph_advance(ch) {
            Some(advance) => advance,
            None if ch.is_ascii() => ASCII_ADVANCE,
            None => 1.0,
        }
    }

    /// Whether the face has a glyph for `ch`, so its advance is the font's own.
    ///
    /// A Chinese character is legitimately unmeasured — it uses the one-em
    /// default — so this says "the face has a glyph", not "the width is right".
    /// The figure tests use it to insist that every ASCII character in a `.hxs`
    /// is really in the face, because ASCII is the half that falls back to a
    /// guess.
    pub fn measured(&self, ch: char) -> bool {
        self.glyph_advance(ch).is_some()
    }

    /// How wide `text` is when it is set at `size`, in logical pixels.
    ///
    /// The sum of advances: no kerning.
    pub fn width(&self, text: &str, size: f32) -> f32 {
        let face = self.face();
        let em: f32 = text
            .chars()
            .map(|ch| {
                match face
                    .as_ref()
                    .and_then(|face| glyph_advance(face, self.upm, ch))
                {
                    Some(advance) => advance,
                    None if ch.is_ascii() => ASCII_ADVANCE,
                    None => 1.0,
                }
            })
            .sum();
        em * size
    }

    /// Distance from the baseline up to the top of the line, in em.
    pub fn ascent(&self) -> f32 {
        self.ascent
    }

    /// Distance from the baseline down to the bottom of the line, in em.
    pub fn descent(&self) -> f32 {
        self.descent
    }

    /// Height of a lower-case `x`, in em: what `1ex` is worth in this face.
    ///
    /// The face's own number from `OS/2`, which is where a typesetter keeps it;
    /// a face too old to carry one answers half the ascent, the stand-in used
    /// wherever the number is unknown. It is not the same as half the line
    /// height: `mid` is a word about lower-case letters, and what hangs below
    /// the baseline has nothing to do with where their tops are.
    pub fn x_height(&self) -> f32 {
        self.x_height
    }

    /// Half the drop from the ascent to the descent, in em.
    pub fn half(&self) -> f32 {
        (self.ascent - self.descent) * 0.5
    }
}

fn glyph_advance(face: &TtfFace<'_>, upm: f32, ch: char) -> Option<f32> {
    let id = face.glyph_index(ch)?;
    Some(f32::from(face.glyph_hor_advance(id)?) / upm)
}

/// The face's x-height in em, or half its ascent when the face does not say.
///
/// `OS/2` carries `sxHeight` from version 2 on; a face without it is old enough
/// that nothing else in it is a better answer. Zero is treated as unknown too:
/// a table that is present but empty is not a measurement.
fn read_x_height(face: &TtfFace<'_>, upm: f32) -> f32 {
    match face.x_height() {
        Some(h) if h > 0 => f32::from(h) / upm,
        _ => f32::from(face.ascender()) / upm * 0.5,
    }
}

/// One of the crate's own faces, marked so a preview leaves it on the stack.
fn embedded(bytes: &'static [u8]) -> Font {
    let mut font =
        Font::from_bytes(bytes).expect("a built-in face is a valid TrueType font");
    font.builtin = true;
    font
}

/// The family name a preview can ask the system for.
///
/// The typographic family (`name` 16) groups the weights; without it the legacy
/// family (1) does. An English record (language `0x409`) wins over a localized
/// one, because that is the name CSS pages usually use; a face with no name
/// table answers `None` and the caller keeps its fallback stack.
fn read_family(face: &TtfFace<'_>) -> Option<String> {
    let mut best: Option<(bool, bool, String)> = None;
    for name in face.names() {
        if (name.name_id != 1 && name.name_id != 16) || !name.is_unicode() {
            continue;
        }
        let Some(value) = name.to_string() else {
            continue;
        };
        let rank = (name.name_id == 16, name.language_id == 0x409);
        if best
            .as_ref()
            .is_none_or(|(typographic, english, _)| rank > (*typographic, *english))
        {
            best = Some((rank.0, rank.1, value));
        }
    }
    best.map(|(_, _, value)| value)
}

/// Advance width of one character in the built-in face, in em.
pub fn advance(ch: char) -> f32 {
    Font::builtin().advance(ch)
}

/// Whether the built-in face has a glyph for `ch`.
pub fn measured(ch: char) -> bool {
    Font::builtin().measured(ch)
}

/// How wide a run is in the built-in face when it is set at `size`, in pixels.
pub fn text_width(text: &str, size: f32) -> f32 {
    Font::builtin().width(text, size)
}

/// Distance from the baseline up to the top of the line, in em.
pub fn ascent() -> f32 {
    Font::builtin().ascent()
}

/// Distance from the baseline down to the bottom of the line, in em.
pub fn descent() -> f32 {
    Font::builtin().descent()
}

/// Height of a lower-case `x` in the built-in face, in em.
pub fn x_height() -> f32 {
    Font::builtin().x_height()
}

/// Which cut of the prose face a run is set in: its weight, and whether it leans.
///
/// Two axes, four values. `bold italic` is a real combination and a writer will
/// ask for it, so it is spelled as one value rather than as two flags that can
/// drift apart: every place that asks "how wide is this" asks the cut.
///
/// Both axes change the face, and both change the room the words take. `bold`
/// is the same family at another point on its weight axis; `italic` is another
/// family, because the upright ones here have no face that leans. A leaning run
/// therefore has its own advances, and is measured in the face it will be drawn
/// in — see `BUILTIN_ITALIC` for why it is a different typeface and why that
/// is the same answer a book gives.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Cut {
    /// Upright, regular weight: everything a figure said before this existed.
    #[default]
    Plain,
    /// A second face, wider than the upright one.
    Bold,
    /// The face designed for leaning: another typeface, not a slant.
    Italic,
    /// Both: the leaning face's bold cut.
    BoldItalic,
}

impl Cut {
    /// The cut made of these two answers.
    pub fn new(bold: bool, italic: bool) -> Self {
        match (bold, italic) {
            (false, false) => Cut::Plain,
            (true, false) => Cut::Bold,
            (false, true) => Cut::Italic,
            (true, true) => Cut::BoldItalic,
        }
    }

    /// The cut a written word names, or `None` for any other word.
    ///
    /// One reading for both places a cut can be written: the inline marker
    /// (`[字]{cut=…}`) and the key on a shape's label (`cut`). A word the
    /// language does not know is refused by whoever asked, which is where the
    /// sentence about what *is* allowed belongs.
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "plain" => Some(Cut::Plain),
            "bold" => Some(Cut::Bold),
            "italic" => Some(Cut::Italic),
            "bold-italic" => Some(Cut::BoldItalic),
            _ => None,
        }
    }

    /// Whether the words are set heavier than the prose around them.
    pub fn bold(self) -> bool {
        matches!(self, Cut::Bold | Cut::BoldItalic)
    }

    /// Whether the words lean.
    pub fn italic(self) -> bool {
        matches!(self, Cut::Italic | Cut::BoldItalic)
    }

    /// The face these words are set in.
    ///
    /// Plain text keeps whatever face the figure brought. A bold or leaning run
    /// takes the file the same family ships for that cut, if the caller gave
    /// one — most CJK families publish each weight as its own file, so the
    /// caller is the only one who knows which weight "bold" means. Without it
    /// the crate's own face answers, which is what an ASCII figure wants.
    ///
    /// `bold-italic` has no file of its own: it leans in the italic face, or
    /// stands upright in the bold one when that is all there is. Making a
    /// leaning face bolder would mean drawing a second set of outlines.
    pub(crate) fn face(self, font: &Font) -> &Font {
        match (self.bold(), self.italic()) {
            (false, false) => font,
            (true, false) => {
                font.bold.as_deref().unwrap_or_else(|| Font::builtin_bold())
            }
            (false, true) => font
                .italic
                .as_deref()
                .unwrap_or_else(|| Font::builtin_italic()),
            (true, true) => font
                .italic
                .as_deref()
                .or(font.bold.as_deref())
                .unwrap_or_else(|| Font::builtin_bold_italic()),
        }
    }
}

/// The faces a figure's text can be set in.
///
/// The first is the UI face the caller brings; the other two are the crate's
/// own, because they are the two a *diagram* needs and a caller's face is the
/// wrong answer for both. A monospaced face has every glyph the same width —
/// digits under a tick that do not wander when the number changes are half of
/// what an axis is. A serif face is a book face: the words in a box that is
/// being quoted from somewhere else read as a quotation, which is what TikZ's
/// `\itshape` and `\ttfamily` are asked for in the tutorial that draws a
/// grammar diagram.
///
/// Only `Ui` comes from the figure's own font. `Mono` is a table of constants;
/// `Serif` is the companion cut of the same family, measured from its own file
/// because serif advances are not the sans ones.
///
/// A leaning run is measured in another face, but only for width. Ascent and
/// descent stay the upright face's: the spacing of a line belongs to the
/// paragraph the run sits in, so a leaning word does not make its neighbours
/// stand further apart.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Face {
    /// The UI face: prose, labels, names.
    #[default]
    Ui,
    /// The monospaced face: numbers, residues, ids.
    Mono,
    /// The serif face: quoted words, the names a book sets in roman.
    Serif,
}
impl Face {
    /// The face a written word names, or `None` for any other word.
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "sans" => Some(Face::Ui),
            "mono" => Some(Face::Mono),
            "serif" => Some(Face::Serif),
            _ => None,
        }
    }

    /// The word a face is written with.
    pub fn word(self) -> &'static str {
        match self {
            Face::Ui => "sans",
            Face::Mono => "mono",
            Face::Serif => "serif",
        }
    }
}

impl Face {
    /// Advance of a full stop in this face, in em.
    ///
    /// Fira Mono's advance is 600/1000 em for every glyph it has, so one number
    /// answers for the whole face — no table, and nothing to regenerate when the
    /// subset changes.
    const MONO_ADVANCE: f32 = 0.600;
    /// Ascent of that face, from its `hhea`: 935/1000.
    const MONO_ASCENT: f32 = 0.935;
    /// Descent of that face, from its `hhea`: 265/1000.
    const MONO_DESCENT: f32 = 0.265;

    // Mono uses a fixed grid. Its drawing depends on the output format.
    pub(crate) fn file(self, font: &Font, cut: Cut) -> Option<&Font> {
        match self {
            Face::Ui => Some(cut.face(font)),
            Face::Mono => None,
            Face::Serif => Some(match (cut.bold(), cut.italic()) {
                (false, false) => Font::builtin_serif(),
                (true, false) => Font::builtin_serif_bold(),
                (false, true) => Font::builtin_serif_italic(),
                (true, true) => Font::builtin_serif_bold_italic(),
            }),
        }
    }

    pub(crate) fn svg_bytes(self, font: &Font, cut: Cut) -> &[u8] {
        if let Some(file) = self.file(font, cut) {
            return file.bytes();
        }
        // SVG uses a bundled outline on the same grid as PDF Courier.
        match cut {
            Cut::Plain => include_bytes!("../../assets/fonts/HxsMono-ascii.ttf"),
            Cut::Bold => include_bytes!("../../assets/fonts/HxsMono-ascii-bold.ttf"),
            Cut::Italic => include_bytes!("../../assets/fonts/HxsMono-ascii-italic.ttf"),
            Cut::BoldItalic => {
                include_bytes!("../../assets/fonts/HxsMono-ascii-bold-italic.ttf")
            }
        }
    }

    pub(crate) fn svg_font(self, font: &Font, cut: Cut) -> Result<TtfFace<'_>, String> {
        TtfFace::parse(self.svg_bytes(font, cut), 0)
            .map_err(|_| format!("SVG writer: cannot read {self:?} {cut:?} font"))
    }

    pub(crate) fn outline_font(
        self,
        font: &Font,
        cut: Cut,
    ) -> Result<TtfFace<'_>, String> {
        let mut face = self.svg_font(font, cut)?;
        // The bundled Noto faces start at 100 and 200. Match CSS normal.
        if cut == Cut::Plain
            && self.file(font, cut).is_some_and(Font::is_builtin)
            && face.is_variable()
        {
            face.set_variation(ttf_parser::Tag::from_bytes(b"wght"), 400.)
                .ok_or("SVG writer: cannot select regular font weight")?;
        }
        Ok(face)
    }

    /// How wide `text` is at `size` in this cut, in logical pixels.
    pub fn width(self, font: &Font, cut: Cut, text: &str, size: f32) -> f32 {
        match self.file(font, cut) {
            Some(file) => file.width(text, size),
            None => text.chars().count() as f32 * Self::MONO_ADVANCE * size,
        }
    }

    /// Advance of one character, in em.
    pub fn advance(self, font: &Font, ch: char) -> f32 {
        match self {
            Face::Ui => font.advance(ch),
            Face::Mono => Self::MONO_ADVANCE,
            Face::Serif => Font::builtin_serif().advance(ch),
        }
    }

    /// Half the drop from the ascent to the descent, in em.
    ///
    /// How far the middle of a line sits above its baseline — the one number a
    /// drawing needs to put a word's centre on a line rather than guessing.
    /// `anchor("center")` is this shift, and a figure that centres two runs of
    /// different sizes on one line asks for the number instead.
    pub fn half(self, font: &Font) -> f32 {
        (self.ascent(font) - self.descent(font)) * 0.5
    }

    /// Distance from the baseline up to the top of the line, in em.
    pub fn ascent(self, font: &Font) -> f32 {
        match self {
            Face::Ui => font.ascent(),
            Face::Mono => Self::MONO_ASCENT,
            Face::Serif => Font::builtin_serif().ascent(),
        }
    }

    /// Height of a lower-case `x`, in em: what a `mid` anchor is measured from.
    ///
    /// The monospaced face has no file here — its numbers are this table — so
    /// it answers with the same stand-in a face without `OS/2` gets, half its
    /// ascent. The two faces that do have files answer from their own.
    pub fn x_height(self, font: &Font) -> f32 {
        match self {
            Face::Ui => font.x_height(),
            Face::Mono => Self::MONO_ASCENT * 0.5,
            Face::Serif => Font::builtin_serif().x_height(),
        }
    }

    /// Distance from the baseline down to the bottom of the line, in em.
    pub fn descent(self, font: &Font) -> f32 {
        match self {
            Face::Ui => font.descent(),
            Face::Mono => Self::MONO_DESCENT,
            Face::Serif => Font::builtin_serif().descent(),
        }
    }
}

#[test]
fn regular_outline_uses_the_css_normal_weight() {
    for face in [Face::Ui, Face::Serif] {
        let font = Font::builtin();
        let mut expected = TtfFace::parse(face.svg_bytes(font, Cut::Plain), 0).unwrap();
        expected
            .set_variation(ttf_parser::Tag::from_bytes(b"wght"), 400.)
            .unwrap();
        let actual = face.outline_font(font, Cut::Plain).unwrap();
        assert_eq!(
            actual.variation_coordinates(),
            expected.variation_coordinates()
        );
    }
}
