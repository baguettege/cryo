use std::{io::Cursor, path::Path};
use anyhow::Result;
use image::{DynamicImage, ImageFormat, GenericImageView};
use imageproc::template_matching::{match_template_parallel, find_extremes, MatchTemplateMethod};

/// An in-memory, PNG-encoded image.
#[derive(Clone)]
pub struct Image {
    image: DynamicImage,
}

impl Image {

    /// Creates a new [`Image`] from `image`.
    pub fn new(image: DynamicImage) -> Self {
        Self { image }
    }

    /// Creates a new [`Image`] from PNG-encoded bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let image = image::load_from_memory_with_format(bytes, ImageFormat::Png)?;
        Ok(Self::new(image))
    }

    /// Converts this image into PNG-encoded bytes.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut buf = Vec::new();
        self.image.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)?;
        Ok(buf)
    }

    /// Saves this image to `path`.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        self.image.save(path)?;
        Ok(())
    }

    /// Returns the dimensions of this image.
    pub fn dimensions(&self) -> (u32, u32) {
        self.image.dimensions()
    }

    /// Crops the image to the given region, relative to the top-left corner.
    pub fn crop(&self, x: u32, y: u32, width: u32, height: u32) -> Self {
        Self { image: self.image.crop_imm(x, y, width, height) }
    }

    /// Returns whether this image contains `template`, based on the given match
    /// threshold.
    ///
    /// The match is based on luminance similarity rather than exact pixel equality,
    /// so differences in color may still produce a match.
    ///
    /// `threshold` should be between `0.0-1.0`. A higher value requires a stronger
    /// match, but may result in fewer matches. A lower value allows more
    /// approximate matches, but may increase false positives.
    ///
    /// # Panics
    ///
    /// Panics if `template` is larger than this image in any dimension.
    pub fn matches(&self, template: &Self, threshold: f32) -> bool {
        let image = self.image.to_luma8();
        let template = template.image.to_luma8();

        let result = match_template_parallel(
            &image,
            &template,
            MatchTemplateMethod::CrossCorrelationNormalized
        );
        let extremes = find_extremes(&result);

        extremes.max_value >= threshold
    }
}