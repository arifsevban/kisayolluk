use std::path::{Path, PathBuf};
use std::process::Command;

use image::imageops::FilterType;
use image::{GrayImage, ImageFormat, ImageReader, Luma};
use tract_onnx::prelude::*;

use crate::config::settings::AppSettings;
use crate::conversion::output_manager::OutputManager;

const MODEL_FILENAME: &str = "u2netp.onnx";
const MODEL_URL: &str =
    "https://github.com/danielgatis/rembg/releases/download/v0.0.0/u2netp.onnx";
const INPUT_SIZE: u32 = 320;
const IMAGENET_MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const IMAGENET_STD: [f32; 3] = [0.229, 0.224, 0.225];

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Removes image backgrounds on demand using a lightweight U2-NetP ONNX model.
///
/// The model is downloaded lazily on first use (~4.4 MB) and loaded/dropped
/// per invocation so idle RAM usage stays at zero.
pub struct BgRemover;

impl BgRemover {
    /// Appends a diagnostic line to `%LOCALAPPDATA%\Kisayolluk\bg.log`.
    pub fn log_line(msg: &str) {
        use std::io::Write;
        let path = Self::model_path()
            .parent()
            .and_then(|p| p.parent())
            .unwrap_or_else(|| Path::new("."))
            .join("bg.log");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(f, "{}", msg);
        }
    }

    /// Returns the local cache path for `u2netp.onnx`.
    pub fn model_path() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join(".cache")))
            .unwrap_or_else(|| PathBuf::from("."));

        base.join("Kisayolluk").join("models").join(MODEL_FILENAME)
    }

    /// Ensures the `u2netp.onnx` model exists locally, downloading it via Windows `curl.exe` if missing.
    pub fn ensure_model() -> Result<PathBuf, String> {
        let path = Self::model_path();
        if path.exists() {
            if let Ok(meta) = std::fs::metadata(&path) {
                if meta.len() > 1_000_000 {
                    return Ok(path);
                }
            }
        }

        let parent = path
            .parent()
            .ok_or_else(|| "Model klasörü belirlenemedi.".to_string())?;
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Model klasörü oluşturulamadı: {}", e))?;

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

        let output = cmd
            .output()
            .map_err(|e| format!("Model indirilemedi (curl.exe): {}", e))?;

        if !output.status.success() {
            let _ = std::fs::remove_file(&tmp_path);
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Model indirme hatası: {}", stderr.trim()));
        }

        let size = std::fs::metadata(&tmp_path).map(|m| m.len()).unwrap_or(0);
        if size < 1_000_000 {
            let _ = std::fs::remove_file(&tmp_path);
            return Err("İndirilen model dosyası eksik veya bozuk.".to_string());
        }

        std::fs::rename(&tmp_path, &path)
            .map_err(|e| format!("Model kaydedilemedi: {}", e))?;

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
            .map_err(|e| format!("Görsel açılamadı: {}", e))?
            .with_guessed_format()
            .map_err(|e| format!("Görsel formatı okunamadı: {}", e))?
            .decode()
            .map_err(|e| format!("Görsel çözümlenemedi: {}", e))?;

        let mut rgba = img.to_rgba8();
        let (orig_w, orig_h) = (rgba.width(), rgba.height());

        // Resize to 320x320 RGB for U2-NetP and release `img` immediately
        let resized_rgb = img.resize_exact(INPUT_SIZE, INPUT_SIZE, FilterType::Triangle).to_rgb8();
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
            .map_err(|e| format!("PNG kaydedilemedi: {}", e))?;

        Ok(output_path)
    }

    /// Loads the ONNX model, runs a single 320x320 inference pass, and drops the model before returning.
    fn run_inference(model_path: &Path, rgb: &image::RgbImage) -> Result<GrayImage, String> {
        let model = tract_onnx::onnx()
            .model_for_path(model_path)
            .map_err(|e| format!("Model yüklenemedi: {}", e))?
            .into_optimized()
            .map_err(|e| format!("Model optimize edilemedi: {}", e))?
            .into_runnable()
            .map_err(|e| format!("Model hazırlanamadı: {}", e))?;

        let side = INPUT_SIZE as usize;
        let plane = side * side;
        let mut nchw = vec![0.0f32; 3 * plane];

        for (idx, pixel) in rgb.pixels().enumerate() {
            nchw[idx] = (pixel[0] as f32 / 255.0 - IMAGENET_MEAN[0]) / IMAGENET_STD[0];
            nchw[plane + idx] = (pixel[1] as f32 / 255.0 - IMAGENET_MEAN[1]) / IMAGENET_STD[1];
            nchw[2 * plane + idx] = (pixel[2] as f32 / 255.0 - IMAGENET_MEAN[2]) / IMAGENET_STD[2];
        }

        let input = tract_ndarray::Array4::from_shape_vec((1, 3, side, side), nchw)
            .map_err(|e| format!("Girdi tensörü oluşturulamadı: {}", e))?;

        let outputs = model
            .run(tvec!(Tensor::from(input).into()))
            .map_err(|e| format!("Arka plan çıkarımı başarısız: {}", e))?;

        let view = outputs[0]
            .to_plain_array_view::<f32>()
            .map_err(|e| format!("Çıktı tensörü okunamadı: {}", e))?;

        let raw: Vec<f32> = view.iter().copied().take(plane).collect();
        if raw.len() != plane {
            return Err("Beklenmeyen model çıktı boyutu.".to_string());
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
