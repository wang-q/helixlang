//! Compare vector and raster cells using the same composition table.
use helixlang::{Bounds, Item, P, Paint, Rgba, Style, compile, pdf, png, svg};
use std::fs;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut f = compile(
        r#"page options() | bbox([[0,0],[360,240]]);
draw rect([0,0],[360,240]) | fill('#ffffff') | stroke('none');
draw text([40,216],"Base composition") | color('#111111');
draw text([15,180],"G") | color('#111111');
draw text([15,140],"A") | color('#111111');
draw text([15,100],"T") | color('#111111');
draw text([15,60],"C") | color('#111111');
draw text([40,18],"Position") | color('#111111');"#,
    )
    .unwrap();
    let mut cells = Vec::new();
    for (i, line) in include_str!("../docs/topics/composition.tsv")
        .lines()
        .skip(1)
        .enumerate()
    {
        for (j, value) in line.split_whitespace().skip(1).enumerate() {
            let v = value.parse::<f32>()? / 40.;
            let x = 40. + i as f32 * 32.;
            let y = 160. - j as f32 * 40.;
            cells.push(Item::Rect {
                min: P::new(x, y),
                max: P::new(x + 32., y + 40.),
                radius: 0.,
                style: Style {
                    fill: Some(Paint::Solid(Rgba::rgb(1. - v, 1. - v * 0.7, 1.))),
                    ..Default::default()
                },
            });
        }
    }
    let area = Bounds {
        min: P::new(40., 40.),
        max: P::new(328., 200.),
    };
    let image = png::rasterize(&f, area, 2, &[png::Layer::Items(&cells)])?;
    fs::create_dir_all("out/hybrid")?;
    fs::write(
        "out/hybrid/mixed.svg",
        svg::to_print_svg(&f, &[(1, &image)])?,
    )?;
    fs::write(
        "out/hybrid/mixed.pdf",
        pdf::to_pdf_with_rasters(&f, &[(1, &image)])?,
    )?;
    f.items.splice(1..1, cells);
    fs::write("out/hybrid/vector.svg", svg::to_print_svg(&f, &[])?)?;
    fs::write("out/hybrid/vector.pdf", pdf::to_pdf(&f)?)?;
    Ok(())
}
