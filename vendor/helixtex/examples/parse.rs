//! Print the syntax tree for a formula passed as the first argument.
fn main() -> Result<(), String> {
    let input = std::env::args()
        .nth(1)
        .unwrap_or_else(|| r"\frac{a_i}{\sqrt{b}}".into());
    println!("{:#?}", helixtex::parse(&input)?);
    Ok(())
}
