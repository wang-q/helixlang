//! PDF output for compiled figures.
use crate::Figure;
use helixdraw_render::pdf;
pub use pdf::PdfMetadata;

/// A borrowed page with an optional whole-figure description.
pub struct PdfPage<'a> {
    pub figure: &'a Figure,
    pub alt: Option<&'a str>,
    #[cfg(feature = "png")]
    pub images: &'a [(usize, &'a crate::png::Raster)],
}
impl<'a> PdfPage<'a> {
    /// Start with an untagged vector page.
    pub fn new(figure: &'a Figure) -> Self {
        Self {
            figure,
            alt: None,
            #[cfg(feature = "png")]
            images: &[],
        }
    }
}

/// Writes one picture as a PDF.
///
/// The page is exactly the picture's box, and every item is drawn on it in the
/// order it appears in the IR.
/// Returns an error for non-finite values, nonpositive page dimensions, missing
/// glyphs or unsupported font outlines, among other PDF writing failures.
pub fn to_pdf(figure: &Figure) -> Result<Vec<u8>, String> {
    pdf::to_pdf(figure.drawing())
}

/// Like [`to_pdf`], with only the supplied document information fields.
pub fn to_pdf_with_metadata(
    figure: &Figure,
    metadata: PdfMetadata<'_>,
) -> Result<Vec<u8>, String> {
    pdf::to_pdf_with_metadata(figure.drawing(), metadata)
}

/// Tag the entire page as one figure with its alternative description.
pub fn to_pdf_with_alt(
    figure: &Figure,
    metadata: PdfMetadata<'_>,
    alt: &str,
) -> Result<Vec<u8>, String> {
    pdf::to_pdf_with_alt(figure.drawing(), metadata, alt)
}

/// Write figures in order with shared font subsets.
pub fn to_pdf_pages(figures: &[&Figure]) -> Result<Vec<u8>, String> {
    let pages: Vec<_> = figures
        .iter()
        .map(|fig| pdf::PdfPage::new(fig.drawing()))
        .collect();
    pdf::to_pdf_document(&pages, Default::default())
}

/// Write a document with independent frames, raster layers and descriptions.
pub fn to_pdf_document(
    input: &[PdfPage<'_>],
    metadata: PdfMetadata<'_>,
) -> Result<Vec<u8>, String> {
    let pages: Vec<_> = input
        .iter()
        .map(|page| pdf::PdfPage {
            figure: page.figure.drawing(),
            alt: page.alt,
            #[cfg(feature = "png")]
            images: page.images,
        })
        .collect();
    pdf::to_pdf_document(&pages, metadata)
}

/// Insert images before the given item indices, or at the end of the page.
#[cfg(feature = "png")]
pub fn to_pdf_with_rasters(
    fig: &Figure,
    images: &[(usize, &crate::png::Raster)],
) -> Result<Vec<u8>, String> {
    pdf::to_pdf_with_rasters(fig.drawing(), images)
}

/// Insert raster layers and optionally tag the whole figure with alternative text.
#[cfg(feature = "png")]
pub fn to_pdf_with_rasters_and_metadata(
    fig: &Figure,
    images: &[(usize, &crate::png::Raster)],
    metadata: PdfMetadata<'_>,
    alt: Option<&str>,
) -> Result<Vec<u8>, String> {
    pdf::to_pdf_with_rasters_and_metadata(fig.drawing(), images, metadata, alt)
}
