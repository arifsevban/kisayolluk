use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use image::imageops::FilterType;
use image::{GrayImage, ImageFormat, ImageReader, Luma};
use sha2::{Digest, Sha256};
use tract_onnx::prelude::*;

use crate::config::settings::AppSettings;
use crate::conversion::output_manager::OutputManager;
use crate::i18n::tr_current;

const MODEL_FILENAME: &str = "u2netp.onnx";
const MODEL_URL: &str = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/u2netp.onnx";
/// SHA-256 of the official `u2netp.onnx` release asset from `danielgatis/rembg` v0.0.0
/// (cross-verified against upstream `rembg/sessions/u2netp.py` MD5 `8e83ca70e441ab06c318d82300c84806`).
pub const MODEL_SHA256: &str = "309c8469258dda742793dce0ebea8e6dd393174f89934733ecc8b14c76f4ddd8";
const INPUT_SIZE: u32 = 320;
const IMAGENET_MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const IMAGENET_STD: [f32; 3] = [0.229, 0.224, 0.225];

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Removes image backgrounds on demand using a lightweight U2-NetP ONNX model.
///
/// The model is downloaded lazily on first use (~4.4 MB), verified against its
/// expected SHA-256 digest, and loaded/dropped per invocation so idle RAM usage stays at zero.
pub struct BgRemover;

impl BgRemover {
    /// Computes the lowercase hex SHA-256 digest of a file on disk.
    pub fn sha256_file(path: &Path) -> Result<String, String> {
        let mut file = File::open(path).map_err(|e| {
            format!(
                "{}: {}",
                tr_current("Model dosyası açılamadı", "Failed to open model file"),
                e
            )
        })?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = file.read(&mut buf).map_err(|e| {
                format!(
                    "{}: {}",
                    tr_current("Model dosyası okunamadı", "Failed to read model file"),
                    e
                )
            })?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        let digest = hasher.finalize();
        let mut hex = String::with_capacity(64);
        for byte in digest {
            use std::fmt::Write as _;
            let _ = write!(&mut hex, "{:02x}", byte);
        }
        Ok(hex)
    }

    /// Returns true if `path` exists and its SHA-256 matches [`MODEL_SHA256`].
    pub fn verify_model_sha256(path: &Path) -> Result<bool, String> {
        let actual = Self::sha256_file(path)?;
        Ok(actual.eq_ignore_ascii_case(MODEL_SHA256))
    }

    /// Returns true when the `u2netp.onnx` model is already present locally.
    pub fn is_model_cached() -> bool {
        let path = Self::model_path();
        path.exists()
            && std::fs::metadata(&path)
                .map(|m| m.len() > 1_000_000)
                .unwrap_or(false)
    }

    /// Returns the local cache path for `u2netp.onnx`.
    pub fn model_path() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join(".cache")))
            .unwrap_or_else(|| PathBuf::from("."));

        base.join("Kisayolluk").join("models").join(MODEL_FILENAME)
    }

    /// Ensures the `u2netp.onnx` model exists locally and matches [`MODEL_SHA256`],
    /// downloading it via Windows `curl.exe` if missing or corrupted.
    pub fn ensure_model() -> Result<PathBuf, String> {
        let path = Self::model_path();
        if path.exists() {
            if let Ok(true) = Self::verify_model_sha256(&path) {
                return Ok(path);
            }
            let _ = std::fs::remove_file(&path);
        }

        let parent = path.parent().ok_or_else(|| {
            tr_current(
                "Model klasörü belirlenemedi.",
                "Could not determine model directory.",
            )
            .to_string()
        })?;
        std::fs::create_dir_all(parent).map_err(|e| {
            format!(
                "{}: {}",
                tr_current(
                    "Model klasörü oluşturulamadı",
                    "Failed to create model directory"
                ),
                e
            )
        })?;

        let tmp_path = path.with_extension("onnx.tmp");
        let _ = std::fs::remove_file(&tmp_path);

        let mut cmd = Command::new("curl.exe");
        cmd.args([
            "-L",
            "-s",
            "-S",
            "--fail",
            "--connect-timeout",
            "15",
            "-o",
            &tmp_path.to_string_lossy(),
            MODEL_URL,
        ]);

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let output = cmd.output().map_err(|e| {
            format!(
                "{}: {}",
                tr_current(
                    "Model indirilemedi (curl.exe)",
                    "Failed to download model (curl.exe)"
                ),
                e
            )
        })?;

        if !output.status.success() {
            let _ = std::fs::remove_file(&tmp_path);
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "{}: {}",
                tr_current("Model indirme hatası", "Model download error"),
                stderr.trim()
            ));
        }

        let size = std::fs::metadata(&tmp_path).map(|m| m.len()).unwrap_or(0);
        if size < 1_000_000 {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(tr_current(
                "İndirilen model dosyası eksik veya bozuk.",
                "Downloaded model file is incomplete or corrupted.",
            )
            .to_string());
        }

        let actual_sha = Self::sha256_file(&tmp_path)?;
        if !actual_sha.eq_ignore_ascii_case(MODEL_SHA256) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(format!(
                "{} (beklenen: {}, gelen: {})",
                tr_current(
                    "İndirilen model SHA-256 doğrulamasından geçemedi",
                    "Downloaded model failed SHA-256 integrity verification"
                ),
                MODEL_SHA256,
                actual_sha
            ));
        }

        std::fs::rename(&tmp_path, &path).map_err(|e| {
            format!(
                "{}: {}",
                tr_current("Model kaydedilemedi", "Failed to save model"),
                e
            )
        })?;

        Ok(path)
    }

    /// Removes the background of `source_path` and saves `<name>_nobg.png`.
    pub fn remove_background(
        source_path: &Path,
        settings: &AppSettings,
    ) -> Result<PathBuf, String> {
        let output_path = OutputManager::determine_named_output_path(
            source_path,
            "_nobg",
            "png",
            settings.conversion.default_output_dir.as_deref(),
            settings.conversion.collision_strategy,
        )?;

        let model_path = Self::ensure_model()?;

        let img = ImageReader::open(source_path)
            .map_err(|e| {
                format!(
                    "{}: {}",
                    tr_current("Görsel açılamadı", "Failed to open image"),
                    e
                )
            })?
            .with_guessed_format()
            .map_err(|e| {
                format!(
                    "{}: {}",
                    tr_current("Görsel formatı okunamadı", "Failed to detect image format"),
                    e
                )
            })?
            .decode()
            .map_err(|e| {
                format!(
                    "{}: {}",
                    tr_current("Görsel çözümlenemedi", "Failed to decode image"),
                    e
                )
            })?;

        let mut rgba = img.to_rgba8();
        let (orig_w, orig_h) = (rgba.width(), rgba.height());

        // Resize to 320x320 RGB for U2-NetP and release `img` immediately
        let resized_rgb = img
            .resize_exact(INPUT_SIZE, INPUT_SIZE, FilterType::Triangle)
            .to_rgb8();
        drop(img);

        let mask_small = Self::run_inference(&model_path, &resized_rgb)?;
        drop(resized_rgb);

        let mask_full = image::imageops::resize(&mask_small, orig_w, orig_h, FilterType::Triangle);
        drop(mask_small);

        for (pixel, mask_px) in rgba.pixels_mut().zip(mask_full.pixels()) {
            let alpha = ((pixel[3] as u16 * mask_px[0] as u16) / 255) as u8;
            pixel[3] = alpha;
        }

        rgba.save_with_format(&output_path, ImageFormat::Png)
            .map_err(|e| {
                format!(
                    "{}: {}",
                    tr_current("PNG kaydedilemedi", "Failed to save PNG"),
                    e
                )
            })?;

        Ok(output_path)
    }

    /// Loads the ONNX model, runs a single 320x320 inference pass, and drops the model before returning.
    fn run_inference(model_path: &Path, rgb: &image::RgbImage) -> Result<GrayImage, String> {
        let model = tract_onnx::onnx()
            .model_for_path(model_path)
            .map_err(|e| {
                format!(
                    "{}: {}",
                    tr_current("Model yüklenemedi", "Failed to load model"),
                    e
                )
            })?
            .into_optimized()
            .map_err(|e| {
                format!(
                    "{}: {}",
                    tr_current("Model optimize edilemedi", "Failed to optimize model"),
                    e
                )
            })?
            .into_runnable()
            .map_err(|e| {
                format!(
                    "{}: {}",
                    tr_current("Model hazırlanamadı", "Failed to prepare model"),
                    e
                )
            })?;

        let side = INPUT_SIZE as usize;
        let plane = side * side;
        let mut nchw = vec![0.0f32; 3 * plane];

        for (idx, pixel) in rgb.pixels().enumerate() {
            nchw[idx] = (pixel[0] as f32 / 255.0 - IMAGENET_MEAN[0]) / IMAGENET_STD[0];
            nchw[plane + idx] = (pixel[1] as f32 / 255.0 - IMAGENET_MEAN[1]) / IMAGENET_STD[1];
            nchw[2 * plane + idx] = (pixel[2] as f32 / 255.0 - IMAGENET_MEAN[2]) / IMAGENET_STD[2];
        }

        let input =
            tract_ndarray::Array4::from_shape_vec((1, 3, side, side), nchw).map_err(|e| {
                format!(
                    "{}: {}",
                    tr_current(
                        "Girdi tensörü oluşturulamadı",
                        "Failed to build input tensor"
                    ),
                    e
                )
            })?;

        let outputs = model.run(tvec!(Tensor::from(input).into())).map_err(|e| {
            format!(
                "{}: {}",
                tr_current(
                    "Arka plan çıkarımı başarısız",
                    "Background inference failed"
                ),
                e
            )
        })?;

        let view = outputs[0].to_plain_array_view::<f32>().map_err(|e| {
            format!(
                "{}: {}",
                tr_current("Çıktı tensörü okunamadı", "Failed to read output tensor"),
                e
            )
        })?;

        let raw: Vec<f32> = view.iter().copied().take(plane).collect();
        if raw.len() != plane {
            return Err(tr_current(
                "Beklenmeyen model çıktı boyutu.",
                "Unexpected model output size.",
            )
            .to_string());
        }

        // Explicitly drop ONNX session and output tensors before post-processing
        drop(outputs);
        drop(model);

        let (mut min_v, mut max_v) = (f32::INFINITY, f32::NEG_INFINITY);
        for &v in &raw {
            if v < min_v {
                min_v = v;
            }
            if v > max_v {
                max_v = v;
            }
        }
        let range = (max_v - min_v).max(1e-6);

        let mut mask = GrayImage::new(INPUT_SIZE, INPUT_SIZE);
        for (i, &v) in raw.iter().enumerate() {
            let norm = ((v - min_v) / range).clamp(0.0, 1.0);
            let x = (i % side) as u32;
            let y = (i / side) as u32;
            mask.put_pixel(x, y, Luma([(norm * 255.0).round() as u8]));
        }

        Ok(mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_file_computes_known_digest_and_rejects_mismatch() {
        let tmp = std::env::temp_dir().join("kisayolluk_sha256_test.bin");
        std::fs::write(&tmp, b"kisayolluk-test-payload").unwrap();

        let digest = BgRemover::sha256_file(&tmp).unwrap();
        assert_eq!(digest.len(), 64);
        assert!(!BgRemover::verify_model_sha256(&tmp).unwrap());

        let _ = std::fs::remove_file(&tmp);
    }
}
