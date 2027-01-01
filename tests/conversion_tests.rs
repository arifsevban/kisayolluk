use image::{ImageBuffer, Rgba};
use kisayolluk::config::settings::{AppSettings, CollisionStrategy};
use kisayolluk::conversion::engine::ConversionEngine;
use kisayolluk::conversion::image_tools::{ImageTools, ResizePreset};
use kisayolluk::conversion::output_manager::OutputManager;
use kisayolluk::files::file_type::SupportedImageFormat;
use std::fs;

#[test]
fn test_target_formats_excludes_source() {
    let png_targets = SupportedImageFormat::targets_for(Some(SupportedImageFormat::Png));
    assert!(!png_targets.contains(&SupportedImageFormat::Png));
    assert!(png_targets.contains(&SupportedImageFormat::Jpeg));
    assert!(png_targets.contains(&SupportedImageFormat::Webp));
    assert!(png_targets.contains(&SupportedImageFormat::Ico));
    assert!(png_targets.contains(&SupportedImageFormat::Gif));
    assert!(png_targets.contains(&SupportedImageFormat::Bmp));
    assert!(png_targets.contains(&SupportedImageFormat::Tiff));

    let jpg_targets = SupportedImageFormat::targets_for(Some(SupportedImageFormat::Jpeg));
    assert!(!jpg_targets.contains(&SupportedImageFormat::Jpeg));
    assert!(jpg_targets.contains(&SupportedImageFormat::Png));
    assert!(jpg_targets.contains(&SupportedImageFormat::Ico));
}

#[test]
fn test_output_manager_collision_strategies() {
    let temp_dir = std::env::temp_dir().join("kisayolluk_test_output");
    let _ = fs::remove_dir_all(&temp_dir);
    let _ = fs::create_dir_all(&temp_dir);

    let test_src = temp_dir.join("ornek_foto.png");
    fs::write(&test_src, b"dummy").unwrap();

    // Direct path (no collision)
    let out_1 = OutputManager::determine_output_path(
        &test_src,
        SupportedImageFormat::Jpeg,
        None,
        CollisionStrategy::AddSuffix,
    )
    .unwrap();
    assert_eq!(out_1, temp_dir.join("ornek_foto.jpg"));

    // Create that file to induce collision
    fs::write(&out_1, b"existing").unwrap();

    // Suffix strategy -> should create ornek_foto_1.jpg
    let out_2 = OutputManager::determine_output_path(
        &test_src,
        SupportedImageFormat::Jpeg,
        None,
        CollisionStrategy::AddSuffix,
    )
    .unwrap();
    assert_eq!(out_2, temp_dir.join("ornek_foto_1.jpg"));

    // Overwrite strategy -> returns direct target
    let out_over = OutputManager::determine_output_path(
        &test_src,
        SupportedImageFormat::Jpeg,
        None,
        CollisionStrategy::Overwrite,
    )
    .unwrap();
    assert_eq!(out_over, out_1);

    // Skip strategy -> errors
    let err_skip = OutputManager::determine_output_path(
        &test_src,
        SupportedImageFormat::Jpeg,
        None,
        CollisionStrategy::Skip,
    );
    assert!(err_skip.is_err());

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_real_image_conversion() {
    let temp_dir = std::env::temp_dir().join("kisayolluk_test_images");
    let _ = fs::remove_dir_all(&temp_dir);
    let _ = fs::create_dir_all(&temp_dir);

    // Create a 320x200 PNG (>256px to verify ICO auto-downscaling too)
    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(320, 200);
    for (x, _y, pixel) in img.enumerate_pixels_mut() {
        if x < 160 {
            *pixel = Rgba([194, 65, 75, 255]);
        } else {
            *pixel = Rgba([40, 180, 120, 128]);
        }
    }

    let png_path = temp_dir.join("sample.png");
    img.save(&png_path).unwrap();
    assert!(png_path.exists());

    let mut settings = AppSettings::default();
    settings.conversion.jpeg_quality = 92;
    settings.conversion.jpeg_background_color = [255, 255, 255];

    // PNG -> JPEG
    let jpg_path =
        ConversionEngine::execute_conversion(&png_path, SupportedImageFormat::Jpeg, &settings)
            .unwrap();
    let decoded_jpg = image::open(&jpg_path).unwrap();
    assert_eq!((decoded_jpg.width(), decoded_jpg.height()), (320, 200));

    // PNG -> WEBP
    let webp_path =
        ConversionEngine::execute_conversion(&png_path, SupportedImageFormat::Webp, &settings)
            .unwrap();
    let decoded_webp = image::open(&webp_path).unwrap();
    assert_eq!((decoded_webp.width(), decoded_webp.height()), (320, 200));

    // PNG -> ICO (auto-resized to <= 256x256)
    let ico_path =
        ConversionEngine::execute_conversion(&png_path, SupportedImageFormat::Ico, &settings)
            .unwrap();
    let decoded_ico = image::open(&ico_path).unwrap();
    assert!(decoded_ico.width() <= 256 && decoded_ico.height() <= 256);

    // PNG -> GIF
    let gif_path =
        ConversionEngine::execute_conversion(&png_path, SupportedImageFormat::Gif, &settings)
            .unwrap();
    let decoded_gif = image::open(&gif_path).unwrap();
    assert_eq!((decoded_gif.width(), decoded_gif.height()), (320, 200));

    // PNG -> BMP
    let bmp_path =
        ConversionEngine::execute_conversion(&png_path, SupportedImageFormat::Bmp, &settings)
            .unwrap();
    let decoded_bmp = image::open(&bmp_path).unwrap();
    assert_eq!((decoded_bmp.width(), decoded_bmp.height()), (320, 200));

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_image_tools_resize_rotate_and_strip() {
    let temp_dir = std::env::temp_dir().join("kisayolluk_test_tools");
    let _ = fs::remove_dir_all(&temp_dir);
    let _ = fs::create_dir_all(&temp_dir);

    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(200, 100);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        *pixel = Rgba([(x % 255) as u8, (y % 255) as u8, 120, 255]);
    }
    let src_path = temp_dir.join("photo.png");
    img.save(&src_path).unwrap();

    let settings = AppSettings::default();

    // 50% resize -> 100x50
    let resized_path = ImageTools::resize(&src_path, ResizePreset::Percent50, &settings).unwrap();
    let resized = image::open(&resized_path).unwrap();
    assert_eq!((resized.width(), resized.height()), (100, 50));

    // 90 deg CW rotate -> 100x200
    let rotated_path = ImageTools::rotate_90_cw(&src_path, &settings).unwrap();
    let rotated = image::open(&rotated_path).unwrap();
    assert_eq!((rotated.width(), rotated.height()), (100, 200));

    // Strip metadata -> clean copy with same dimensions
    let clean_path = ImageTools::strip_metadata(&src_path, &settings).unwrap();
    let clean = image::open(&clean_path).unwrap();
    assert_eq!((clean.width(), clean.height()), (200, 100));

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_bg_remover_inference() {
    let model = kisayolluk::conversion::BgRemover::model_path();
    if !model.exists() {
        return;
    }

    let temp_dir = std::env::temp_dir().join("kisayolluk_test_bg");
    let _ = fs::remove_dir_all(&temp_dir);
    let _ = fs::create_dir_all(&temp_dir);

    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(120, 120);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        if x > 30 && x < 90 && y > 30 && y < 90 {
            *pixel = Rgba([200, 40, 40, 255]);
        } else {
            *pixel = Rgba([240, 240, 240, 255]);
        }
    }

    let src_path = temp_dir.join("subject.png");
    img.save(&src_path).unwrap();

    let settings = AppSettings::default();
    let out_path = kisayolluk::conversion::BgRemover::remove_background(&src_path, &settings)
        .expect("BgRemover::remove_background failed");

    assert!(out_path.exists());
    assert!(out_path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .contains("_nobg.png"));

    let _ = fs::remove_dir_all(&temp_dir);
}
