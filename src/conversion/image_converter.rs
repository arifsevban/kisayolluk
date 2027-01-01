use crate::config::settings::AppSettings;
use crate::files::file_type::SupportedImageFormat;
use image::imageops::FilterType;
use image::{ColorType, DynamicImage, GenericImageView, ImageFormat, Rgb, RgbImage};
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

pub struct ImageConverter;

impl ImageConverter {
    pub fn decode_image(source_path: &Path) -> Result<DynamicImage, String> {
        image::ImageReader::open(source_path)
            .map_err(|e| format!("Dosya açılamadı: {}", e))?
            .with_guessed_format()
            .map_err(|e| format!("Görsel formatı okunamadı: {}", e))?
            .decode()
            .map_err(|e| {
                format!(
                    "Görsel çözümlenemedi (bozuk dosya veya desteklenmeyen alt format): {}",
                    e
                )
            })
    }

    pub fn convert(
        source_path: &Path,
        target_path: &Path,
        target_format: SupportedImageFormat,
        settings: &AppSettings,
    ) -> Result<PathBuf, String> {
        let img = Self::decode_image(source_path)?;
        Self::save_image(&img, target_path, target_format, settings)
    }

    pub fn save_image(
        img: &DynamicImage,
        target_path: &Path,
        target_format: SupportedImageFormat,
        settings: &AppSettings,
    ) -> Result<PathBuf, String> {
        let file =
            File::create(target_path).map_err(|e| format!("Hedef dosya oluşturulamadı: {}", e))?;
        let mut writer = BufWriter::new(file);

        match target_format {
            SupportedImageFormat::Jpeg => {
                let rgb_img =
                    Self::composite_on_background(img, settings.conversion.jpeg_background_color);
                let quality = settings.conversion.jpeg_quality.clamp(1, 100);
                let mut encoder =
                    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut writer, quality);
                encoder
                    .encode(
                        rgb_img.as_raw(),
                        rgb_img.width(),
                        rgb_img.height(),
                        ColorType::Rgb8.into(),
                    )
                    .map_err(|e| format!("JPEG kodlama hatası: {}", e))?;
            }
            SupportedImageFormat::Png => {
                img.write_to(&mut writer, ImageFormat::Png)
                    .map_err(|e| format!("PNG dönüştürme hatası: {}", e))?;
            }
            SupportedImageFormat::Webp => {
                img.write_to(&mut writer, ImageFormat::WebP)
                    .map_err(|e| format!("WEBP dönüştürme hatası: {}", e))?;
            }
            SupportedImageFormat::Ico => {
                let (w, h) = img.dimensions();
                let icon_img = if w > 256 || h > 256 {
                    img.resize(256, 256, FilterType::Lanczos3)
                } else {
                    img.clone()
                };
                icon_img
                    .write_to(&mut writer, ImageFormat::Ico)
                    .map_err(|e| format!("ICO dönüştürme hatası: {}", e))?;
            }
            SupportedImageFormat::Gif => {
                img.write_to(&mut writer, ImageFormat::Gif)
                    .map_err(|e| format!("GIF dönüştürme hatası: {}", e))?;
            }
            SupportedImageFormat::Bmp => {
                // Blend alpha onto background color to prevent BMP alpha glitches
                let rgb_img =
                    Self::composite_on_background(img, settings.conversion.jpeg_background_color);
                let dyn_rgb = DynamicImage::ImageRgb8(rgb_img);
                dyn_rgb
                    .write_to(&mut writer, ImageFormat::Bmp)
                    .map_err(|e| format!("BMP dönüştürme hatası: {}", e))?;
            }
            SupportedImageFormat::Tiff => {
                img.write_to(&mut writer, ImageFormat::Tiff)
                    .map_err(|e| format!("TIFF dönüştürme hatası: {}", e))?;
            }
        }

        Ok(target_path.to_path_buf())
    }

    pub fn composite_on_background(img: &DynamicImage, bg: [u8; 3]) -> RgbImage {
        if let DynamicImage::ImageRgb8(rgb) = img {
            return rgb.clone();
        }

        let (width, height) = img.dimensions();
        let mut rgb_img = RgbImage::new(width, height);
        let rgba = img.to_rgba8();

        for y in 0..height {
            for x in 0..width {
                let p = rgba.get_pixel(x, y);
                let a = p[3] as f32 / 255.0;
                let r = ((p[0] as f32 * a) + (bg[0] as f32 * (1.0 - a))).round() as u8;
                let g = ((p[1] as f32 * a) + (bg[1] as f32 * (1.0 - a))).round() as u8;
                let b = ((p[2] as f32 * a) + (bg[2] as f32 * (1.0 - a))).round() as u8;
                rgb_img.put_pixel(x, y, Rgb([r, g, b]));
            }
        }

        rgb_img
    }
}
