use kisayolluk::config::settings::{AppSettings, CollisionStrategy};
use kisayolluk::files::file_type::SupportedImageFormat;
use kisayolluk::platform::windows::keyboard::parse_hotkey_string;

#[test]
fn test_hotkey_parsing() {
    let (_mods, key) = parse_hotkey_string("Ctrl+Alt+Space");
    assert_eq!(key, 0x20); // VK_SPACE

    let (_mods_k, key_k) = parse_hotkey_string("Alt+K");
    assert_eq!(key_k, b'K' as u32);

    let (_mods_f1, key_f1) = parse_hotkey_string("Alt+F1");
    assert_eq!(key_f1, 0x70); // VK_F1
}

#[test]
fn test_settings_serialization_roundtrip() {
    let mut settings = AppSettings::default();
    assert_eq!(settings.shortcuts.global_shortcut, "Ctrl+Alt+Space");
    assert!(settings.shortcuts.middle_click_enabled);

    settings.conversion.jpeg_quality = 85;
    settings.conversion.collision_strategy = CollisionStrategy::Overwrite;
    settings.shortcuts.middle_click_enabled = false;
    settings.shortcuts.global_shortcut = "Alt+K".to_string();

    let json = serde_json::to_string(&settings).unwrap();
    let deserialized: AppSettings = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.conversion.jpeg_quality, 85);
    assert_eq!(
        deserialized.conversion.collision_strategy,
        CollisionStrategy::Overwrite
    );
    assert!(!deserialized.shortcuts.middle_click_enabled);
    assert_eq!(deserialized.shortcuts.global_shortcut, "Alt+K");
}

#[test]
fn test_supported_format_extensions() {
    assert_eq!(
        SupportedImageFormat::from_extension("png"),
        Some(SupportedImageFormat::Png)
    );
    assert_eq!(
        SupportedImageFormat::from_extension("jpg"),
        Some(SupportedImageFormat::Jpeg)
    );
    assert_eq!(
        SupportedImageFormat::from_extension("jpeg"),
        Some(SupportedImageFormat::Jpeg)
    );
    assert_eq!(
        SupportedImageFormat::from_extension("webp"),
        Some(SupportedImageFormat::Webp)
    );
    assert_eq!(
        SupportedImageFormat::from_extension("ico"),
        Some(SupportedImageFormat::Ico)
    );
    assert_eq!(
        SupportedImageFormat::from_extension("gif"),
        Some(SupportedImageFormat::Gif)
    );
    assert_eq!(
        SupportedImageFormat::from_extension("bmp"),
        Some(SupportedImageFormat::Bmp)
    );
    assert_eq!(
        SupportedImageFormat::from_extension("tiff"),
        Some(SupportedImageFormat::Tiff)
    );
    assert_eq!(
        SupportedImageFormat::from_extension("tif"),
        Some(SupportedImageFormat::Tiff)
    );
    assert_eq!(SupportedImageFormat::from_extension("exe"), None);
    assert_eq!(SupportedImageFormat::from_extension("txt"), None);
}

#[test]
fn test_language_setting_and_i18n() {
    use kisayolluk::config::settings::Language;
    use kisayolluk::i18n::Strings;

    let mut settings = AppSettings::default();
    assert_eq!(settings.general.language, Language::Tr);

    settings.general.language = Language::En;
    let json = serde_json::to_string(&settings).unwrap();
    assert!(json.contains("\"language\": \"en\"") || json.contains("\"language\":\"en\""));
    let parsed: AppSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.general.language, Language::En);

    let tr = Strings::new(Language::Tr);
    let en = Strings::new(Language::En);
    assert_eq!(tr.petal_convert_title(), "Dönüştür");
    assert_eq!(en.petal_convert_title(), "Convert");
    assert_eq!(tr.petal_bg_title(), "Arka Plan");
    assert_eq!(en.petal_bg_title(), "Remove BG");
    assert_eq!(en.open_folder(), "Open Folder");
}
