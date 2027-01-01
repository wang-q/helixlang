//! Print the named colors and their SVG values for the skill reference.

use helixlang_figure::palette;

fn main() {
    for name in palette::NAMES {
        if let Some(color) = palette::get(name) {
            println!("{name}\t{}\t{:.2}", color.hex(), color.a);
        } else {
            assert_eq!(name, "none");
            println!("{name}");
        }
    }
}
