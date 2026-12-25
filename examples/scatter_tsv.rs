//! Render the dense grid in design note 20 without materializing per-point items.
use helixlang::{P, Rgba, compile, png, table};
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let points =
        table::read_points(&fs::read_to_string("out/scale/samples.tsv")?, "x", "y")
            .map_err(|e| e.to_string())?;
    let mut centers = Vec::with_capacity(points.len());
    for (x, y) in points {
        if !(0.0..=999.).contains(&x) || !(0.0..=999.).contains(&y) {
            return Err("Expected grid coordinates in [0, 999]".into());
        }
        centers.push(P::new((x / 999. * 1000.) as f32, (y / 999. * 1000.) as f32));
    }
    let frame = compile("page options(bbox=[[-4,-4],[1004,1004]]);")
        .expect("valid fixed page bounds");
    let layer = png::Layer::Points {
        centers: &centers,
        radius: 4.,
        color: Rgba::with_alpha(0.1, 0.4, 0.8, 0.08),
        clip: None,
    };
    let bytes = png::render(&frame, 1, &[layer])?;
    fs::write("out/scale/points.png", &bytes)?;
    println!("{} points, {} PNG bytes", centers.len(), bytes.len());
    Ok(())
}
