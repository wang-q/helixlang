//! Repack the PDF TrueType subset with the character map web fonts need.
use std::collections::BTreeMap;
use ttf_parser::{Face, RawFace, Tag};

fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

pub(super) fn subset(
    data: &[u8],
    chars: &BTreeMap<char, u16>,
    weight: u16,
) -> Result<Vec<u8>, String> {
    let original = Face::parse(data, 0).map_err(|e| e.to_string())?;
    if original.tables().glyf.is_none() {
        return Err("SVG subsetting requires TrueType outlines".into());
    }
    if !original.is_subsetting_allowed() {
        return Err("Font does not allow subsetting".into());
    }
    let ids = chars.values().copied().collect::<Vec<_>>();
    let remap = subsetter::GlyphRemapper::new_from_glyphs_sorted(&ids);
    let reduced = subsetter::subset_with_variations(
        data,
        0,
        &[(subsetter::Tag::new(b"wght"), weight as f32)],
        &remap,
    )
    .map_err(|e| format!("SVG subset: {e}"))?;
    let raw = RawFace::parse(&reduced, 0).map_err(|e| e.to_string())?;
    let mut tables = BTreeMap::new();
    for record in raw.table_records {
        let bytes = raw.table(record.tag).ok_or("Invalid subset table")?;
        tables.insert(record.tag, bytes);
    }
    // One Unicode full-repertoire subtable, format 12, with singleton groups.
    let mut cmap = vec![0, 0, 0, 1, 0, 3, 0, 10, 0, 0, 0, 12, 0, 12, 0, 0];
    let count = chars.len() as u32;
    for n in [16 + 12 * count, 0, count] {
        cmap.extend(n.to_be_bytes())
    }
    for (&ch, &gid) in chars {
        let new = remap.get(gid).ok_or("Missing subset glyph")?;
        for n in [ch as u32, ch as u32, new as u32] {
            cmap.extend(n.to_be_bytes())
        }
    }
    tables.insert(Tag::from_bytes(b"cmap"), &cmap);
    for tag in [b"OS/2", b"name"] {
        let tag = Tag::from_bytes(tag);
        tables.insert(
            tag,
            original
                .raw_face()
                .table(tag)
                .ok_or("Missing required web font table")?,
        );
    }
    let count = tables.len() as u16;
    let selector = count.ilog2() as u16;
    let search = 16 << selector;
    let mut out = vec![0, 1, 0, 0];
    for n in [count, search, selector, count * 16 - search] {
        out.extend(n.to_be_bytes())
    }
    out.resize(12 + 16 * tables.len(), 0);
    let mut adjustment = None;
    for (i, (tag, bytes)) in tables.into_iter().enumerate() {
        let start = out.len();
        out.extend(bytes);
        out.resize(out.len().next_multiple_of(4), 0);
        if tag == Tag::from_bytes(b"head") {
            if bytes.len() < 12 {
                return Err("Invalid subset header".into());
            }
            out[start + 8..start + 12].fill(0);
            adjustment = Some(start + 8);
        }
        let record = [
            tag.0,
            checksum(&out[start..]),
            start as u32,
            bytes.len() as u32,
        ];
        for (j, n) in record.into_iter().enumerate() {
            let p = 12 + i * 16 + j * 4;
            out[p..p + 4].copy_from_slice(&n.to_be_bytes())
        }
    }
    let p = adjustment.ok_or("Missing subset header")?;
    let value = 0xb1b0afbau32.wrapping_sub(checksum(&out));
    out[p..p + 4].copy_from_slice(&value.to_be_bytes());
    Ok(out)
}

#[test]
fn unicode_and_advances_round_trip() {
    use helixlang_figure::font as fonts;
    let font = crate::Font::builtin();
    let bytes = fonts::outline_bytes(crate::Face::Ui, font, crate::Cut::Plain);
    let source = Face::parse(bytes, 0).unwrap();
    let used = "Aaz09"
        .chars()
        .map(|c| (c, source.glyph_index(c).unwrap().0))
        .collect();
    let buf = subset(bytes, &used, 100).unwrap();
    assert_eq!(checksum(&buf), 0xb1b0afba);
    let small = Face::parse(&buf, 0).unwrap();
    assert!(small.glyph_index('B').is_none());
    for (c, g) in used {
        assert_eq!(
            source.glyph_hor_advance(ttf_parser::GlyphId(g)),
            small.glyph_hor_advance(small.glyph_index(c).unwrap())
        );
    }
}
