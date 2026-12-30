use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CollisionStrategy {
    AddSuffix,
    Overwrite,
    Skip,
}

impl Default for CollisionStrategy {
    fn default() -> Self {
        Self::AddSuffix
    }
}

fn default_true() -> bool {
    true
}

fn default_global_shortcut() -> String {
    "Ctrl+Alt+Space".to_string()
}

fn default_double_click_time_ms() -> u32 {
    400
}

fn default_menu_size() -> u32 {
    260
}

fn default_animation_duration_ms() -> u32 {
    150
}

fn default_theme() -> String {
    "dark".to_string()
}

fn default_jpeg_quality() -> u8 {
    90
}

fn default_jpeg_bg() -> [u8; 3] {
    [255, 255, 255]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Tr,
    En,
}

impl Default for Language {
    fn default() -> Self {
        Self::Tr
    }
}

impl Language {
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Tr => "tr",
            Self::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Self::En,
            _ => Self::Tr,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralSettings {
    pub start_with_windows: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub show_tray_icon: bool,
    #[serde(default)]
    pub language: Language,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            enabled: true,
            show_tray_icon: true,
            language: Language::Tr,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ShortcutSettings {
    #[serde(default = "default_global_shortcut")]
    pub global_shortcut: String,
    #[serde(default = "default_true")]
    pub middle_click_enabled: bool,
    /// Legacy field kept for backwards-compatible config deserialization.
    #[serde(default)]
    pub double_right_click_enabled: bool,
    /// Legacy field kept for backwards-compatible config deserialization.
    #[serde(default = "default_double_click_time_ms")]
    pub double_click_time_ms: u32,
}

impl Default for ShortcutSettings {
    fn default() -> Self {
        Self {
            global_shortcut: default_global_shortcut(),
            middle_click_enabled: true,
            double_right_click_enabled: false,
            double_click_time_ms: default_double_click_time_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    #[serde(default = "default_menu_size")]
    pub menu_size: u32,
    #[serde(default = "default_animation_duration_ms")]
    pub animation_duration_ms: u32,
    #[serde(default = "default_theme")]
    pub theme: String,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            menu_size: default_menu_size(),
            animation_duration_ms: default_animation_duration_ms(),
            theme: default_theme(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversionSettings {
    pub default_output_dir: Option<PathBuf>,
    #[serde(default = "default_jpeg_quality")]
    pub jpeg_quality: u8,
    #[serde(default = "default_jpeg_bg")]
    pub jpeg_background_color: [u8; 3],
    pub collision_strategy: CollisionStrategy,
}

impl Default for ConversionSettings {
    fn default() -> Self {
        Self {
            default_output_dir: None,
            jpeg_quality: default_jpeg_quality(),
            jpeg_background_color: default_jpeg_bg(),
            collision_strategy: CollisionStrategy::AddSuffix,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub general: GeneralSettings,
    pub shortcuts: ShortcutSettings,
    pub appearance: AppearanceSettings,
    pub conversion: ConversionSettings,
}
