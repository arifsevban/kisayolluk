use image::imageops::FilterType;
use image::GenericImageView;
use std::path::{Path, PathBuf};

use crate::config::settings::AppSettings;
use crate::conversion::image_converter::ImageConverter;
use crate::conversion::output_manager::OutputManager;
use crate::files::file_type::SupportedImageFormat;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizePreset {
    Percent75,
    Percent50,
    Percent25,
    Fit1080p,
    Fit720p,
}

impl ResizePreset {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "75pct" => Some(Self::Percent75),
            "50pct" => Some(Self::Percent50),
            "25pct" => Some(Self::Percent25),
            "1080p" => Some(Self::Fit1080p),
            "720p" => Some(Self::Fit720p),
            _ => None,
        }
    }

    pub fn id(&self) -> &'static str {
        match self {
            Self::Percent75 => "75pct",
            Self::Percent50 => "50pct",
            Self::Percent25 => "25pct",
            Self::Fit1080p => "1080p",
            Self::Fit720p => "720p",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Percent75 => "%75",
            Self::Percent50 => "%50",
            Self::Percent25 => "%25",
            Self::Fit1080p => "1080p",
            Self::Fit720p => "720p",
        }
    }

    pub fn suffix(&self) -> &'static str {
        match self {
            Self::Percent75 => "_75pct",
            Self::Percent50 => "_50pct",
            Self::Percent25 => "_25pct",
            Self::Fit1080p => "_1080p",
            Self::Fit720p => "_720p",
        }
    }

    pub fn all() -> &'static [ResizePreset] {
        &[
            Self::Percent75,
            Self::Percent50,
            Self::Percent25,
            Self::Fit1080p,
            Self::Fit720p,
        ]
    }
}

pub struct ImageTools;

impl ImageTools {
    fn resolve_source_format(source_path: &Path) -> SupportedImageFormat {
        source_path
            .extension()
            .and_then(|e| e.to_str())
            .and_then(SupportedImageFormat::from_extension)
            .unwrap_or(SupportedImageFormat::Png)
    }

    /// Resizes `source_path` using Lanczos3 filtering and saves next to the original file.
    pub fn resize(
        source_path: &Path,
        preset: ResizePreset,
        settings: &AppSettings,
    ) -> Result<PathBuf, String> {
        let format = Self::resolve_source_format(source_path);
        let output_path = OutputManager::determine_named_output_path(
            source_path,
            preset.suffix(),
            format.default_extension(),
            settings.conversion.default_output_dir.as_deref(),
            settings.conversion.collision_strategy,
        )?;

        let img = ImageConverter::decode_image(source_path)?;
        let (w, h) = img.dimensions();

        let resized = match preset {
            ResizePreset::Percent75 => {
                let nw = ((w as f32 * 0.75).round() as u32).max(1);
                let nh = ((h as f32 * 0.75).round() as u32).max(1);
                img.resize_exact(nw, nh, FilterType::Lanczos3)
            }
            ResizePreset::Percent50 => {
                let nw = ((w as f32 * 0.50).round() as u32).max(1);
                let nh = ((h as f32 * 0.50).round() as u32).max(1);
                img.resize_exact(nw, nh, FilterType::Lanczos3)
            }
            ResizePreset::Percent25 => {
                let nw = ((w as f32 * 0.25).round() as u32).max(1);
                let nh = ((h as f32 * 0.25).round() as u32).max(1);
                img.resize_exact(nw, nh, FilterType::Lanczos3)
            }
            ResizePreset::Fit1080p => {
                if w > 1920 || h > 1080 {
                    img.resize(1920, 1080, FilterType::Lanczos3)
                } else {
                    img
                }
            }
            ResizePreset::Fit720p => {
                if w > 1280 || h > 720 {
                    img.resize(1280, 720, FilterType::Lanczos3)
                } else {
                    img
                }
            }
        };

        ImageConverter::save_image(&resized, &output_path, format, settings)
    }

    /// Rotates `source_path` 90 degrees clockwise and saves as `<name>_rot.<ext>`.
    pub fn rotate_90_cw(source_path: &Path, settings: &AppSettings) -> Result<PathBuf, String> {
        let format = Self::resolve_source_format(source_path);
        let output_path = OutputManager::determine_named_output_path(
            source_path,
            "_rot",
            format.default_extension(),
            settings.conversion.default_output_dir.as_deref(),
            settings.conversion.collision_strategy,
        )?;

        let img = ImageConverter::decode_image(source_path)?;
        let rotated = img.rotate90();
        ImageConverter::save_image(&rotated, &output_path, format, settings)
    }

    /// Strips EXIF/GPS/camera metadata by re-encoding clean pixel data as `<name>_clean.<ext>`.
    pub fn strip_metadata(source_path: &Path, settings: &AppSettings) -> Result<PathBuf, String> {
        let format = Self::resolve_source_format(source_path);
        let output_path = OutputManager::determine_named_output_path(
            source_path,
            "_clean",
            format.default_extension(),
            settings.conversion.default_output_dir.as_deref(),
            settings.conversion.collision_strategy,
        )?;

        let img = ImageConverter::decode_image(source_path)?;
        ImageConverter::save_image(&img, &output_path, format, settings)
    }
}
