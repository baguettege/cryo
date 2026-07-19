use std::{sync::LazyLock, io::Cursor, path::Path};
use anyhow::Result;
use image::{DynamicImage, ImageFormat, GenericImageView};
use imageproc::template_matching::{match_template_parallel, find_extremes, MatchTemplateMethod};
use ocrs::{OcrEngine, OcrEngineParams, ImageSource};
use rten::Model;

static OCR_ENGINE: LazyLock<OcrEngine> = LazyLock::new(|| {
    let detection_model =
        Model::load_static_slice(include_bytes!("../../../resources/text-detection.rten"))
            .expect("embedded detection model is corrupt");
    let recognition_model =
        Model::load_static_slice(include_bytes!("../../../resources/text-recognition.rten"))
            .expect("embedded recognition model is corrupt");

    OcrEngine::new(OcrEngineParams {
        detection_model: Some(detection_model),
        recognition_model: Some(recognition_model),
        ..Default::default()
    })
    .expect("error initializing OCR engine")
});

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

    /// Recognizes text in the image.
    ///
    /// Returns the recognized lines of text in reading order.
    pub fn text(&self) -> Result<Vec<String>> {
        let image = self.image.to_rgb8();
        let source = ImageSource::from_bytes(image.as_raw(), image.dimensions())?;

        let input = OCR_ENGINE.prepare_input(source)?;
        let word_rects = OCR_ENGINE.detect_words(&input)?;
        let line_rects = OCR_ENGINE.find_text_lines(&input, &word_rects);
        let lines = OCR_ENGINE.recognize_text(&input, &line_rects)?;

        let lines = lines
            .iter()
            .flatten()
            .map(ToString::to_string)
            .collect();
        Ok(lines)
    }
}