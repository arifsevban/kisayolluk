use std::sync::atomic::{AtomicU8, Ordering};

use crate::config::settings::Language;

static CURRENT_LANG: AtomicU8 = AtomicU8::new(0); // 0 = Tr, 1 = En

/// Updates the process-wide active UI language used by low-level error helpers.
pub fn set_current_language(lang: Language) {
    let code = match lang {
        Language::Tr => 0,
        Language::En => 1,
    };
    CURRENT_LANG.store(code, Ordering::Relaxed);
}

/// Returns the active UI language.
#[inline]
pub fn current_language() -> Language {
    match CURRENT_LANG.load(Ordering::Relaxed) {
        1 => Language::En,
        _ => Language::Tr,
    }
}

/// Returns a localized static string for the given Turkish/English pair.
#[inline]
pub fn tr(lang: Language, turkish: &'static str, english: &'static str) -> &'static str {
    match lang {
        Language::Tr => turkish,
        Language::En => english,
    }
}

/// Returns a localized static string using the active process language.
#[inline]
pub fn tr_current(turkish: &'static str, english: &'static str) -> &'static str {
    tr(current_language(), turkish, english)
}

pub struct Strings {
    pub lang: Language,
}

impl Strings {
    pub fn new(lang: Language) -> Self {
        Self { lang }
    }

    #[inline]
    pub fn pick(&self, tr_text: &'static str, en_text: &'static str) -> &'static str {
        tr(self.lang, tr_text, en_text)
    }

    // Radial menu primary petals
    pub fn petal_convert_title(&self) -> &'static str {
        self.pick("Dönüştür", "Convert")
    }
    pub fn petal_convert_sub(&self) -> &'static str {
        self.pick("Format", "Format")
    }
    pub fn petal_bg_title(&self) -> &'static str {
        self.pick("Arka Plan", "Remove BG")
    }
    pub fn petal_bg_sub(&self) -> &'static str {
        self.pick("Şeffaf PNG", "Transparent")
    }
    pub fn petal_resize_title(&self) -> &'static str {
        self.pick("Boyutlandır", "Resize")
    }
    pub fn petal_resize_sub(&self) -> &'static str {
        self.pick("Ölçekle", "Scale")
    }
    pub fn petal_tools_title(&self) -> &'static str {
        self.pick("Araçlar", "Tools")
    }
    pub fn petal_tools_sub(&self) -> &'static str {
        self.pick("Kopyala · Düzenle", "Copy · Edit")
    }

    // Resize satellite sublabels
    pub fn resize_scale_sub(&self) -> &'static str {
        self.pick("ölçek", "scale")
    }

    // Tools satellite entries
    pub fn tool_strip_exif(&self) -> &'static str {
        self.pick("EXIF Sil", "Strip EXIF")
    }
    pub fn tool_strip_exif_sub(&self) -> &'static str {
        self.pick("temiz", "clean")
    }
    pub fn tool_rotate_sub(&self) -> &'static str {
        self.pick("döndür", "rotate")
    }
    pub fn tool_copy_path(&self) -> &'static str {
        self.pick("Yol", "Path")
    }
    pub fn tool_copy_path_sub(&self) -> &'static str {
        self.pick("kopyala", "copy")
    }
    pub fn tool_copy_image(&self) -> &'static str {
        self.pick("Panoya", "Clipboard")
    }
    pub fn tool_copy_image_sub(&self) -> &'static str {
        self.pick("görsel", "image")
    }

    // Toast messages
    pub fn open_folder(&self) -> &'static str {
        self.pick("Klasörü Aç", "Open Folder")
    }
    pub fn folder_selected(&self) -> &'static str {
        self.pick(
            "Klasör seçildi. İşlem için bir görsel dosyası seçin.",
            "Folder selected. Select an image file.",
        )
    }
    pub fn unsupported_format(&self, ext: &str) -> String {
        match self.lang {
            Language::Tr => format!(
                "Desteklenmeyen format (.{}).\nPNG, JPG, WEBP, ICO, GIF, BMP, TIFF seçin.",
                ext
            ),
            Language::En => format!(
                "Unsupported format (.{}).\nSelect PNG, JPG, WEBP, ICO, GIF, BMP, or TIFF.",
                ext
            ),
        }
    }
    pub fn no_selection(&self) -> &'static str {
        self.pick(
            "Önce bir görsel dosyası seçin.",
            "Select an image file first.",
        )
    }
    pub fn multiple_selection(&self, count: usize) -> String {
        match self.lang {
            Language::Tr => format!("Devam etmek için tek bir dosya seçin ({} seçili).", count),
            Language::En => format!("Select a single file to continue ({} selected).", count),
        }
    }
    pub fn unsupported_app(&self) -> &'static str {
        self.pick(
            "Dosya Gezgini veya Masaüstü'nde bir dosya seçin.",
            "Select a file in File Explorer or on the Desktop.",
        )
    }
    pub fn downloading_model(&self) -> &'static str {
        self.pick(
            "Yapay zeka modeli indiriliyor (~4.4 MB)...",
            "Downloading background removal model (~4.4 MB)...",
        )
    }
    pub fn copied_image(&self) -> &'static str {
        self.pick("Görsel panoya kopyalandı.", "Image copied to clipboard.")
    }
    pub fn copied_path(&self) -> &'static str {
        self.pick("Dosya yolu kopyalandı.", "File path copied.")
    }
    pub fn about_message(&self, app_name: &str, version: &str) -> String {
        match self.lang {
            Language::Tr => format!("{} v{} · Minimal Görsel İşlem Aracı", app_name, version),
            Language::En => format!("{} v{} · Minimal Image Utility", app_name, version),
        }
    }
    pub fn err_convert(&self, err: &str) -> String {
        match self.lang {
            Language::Tr => format!("Dönüştürme hatası: {}", err),
            Language::En => format!("Conversion failed: {}", err),
        }
    }
    pub fn err_bg_remove(&self, err: &str) -> String {
        match self.lang {
            Language::Tr => format!("Arka plan silme hatası: {}", err),
            Language::En => format!("Background removal failed: {}", err),
        }
    }
    pub fn err_resize(&self, err: &str) -> String {
        match self.lang {
            Language::Tr => format!("Boyutlandırma hatası: {}", err),
            Language::En => format!("Resize failed: {}", err),
        }
    }
    pub fn err_clipboard(&self, err: &str) -> String {
        match self.lang {
            Language::Tr => format!("Pano hatası: {}", err),
            Language::En => format!("Clipboard error: {}", err),
        }
    }
    pub fn err_rotate(&self, err: &str) -> String {
        match self.lang {
            Language::Tr => format!("Döndürme hatası: {}", err),
            Language::En => format!("Rotation failed: {}", err),
        }
    }
    pub fn err_strip_exif(&self, err: &str) -> String {
        match self.lang {
            Language::Tr => format!("EXIF temizleme hatası: {}", err),
            Language::En => format!("EXIF strip failed: {}", err),
        }
    }
    pub fn err_hotkey(&self, err: &str) -> String {
        match self.lang {
            Language::Tr => format!("Kısayol kaydedilemedi: {}", err),
            Language::En => format!("Could not register shortcut: {}", err),
        }
    }
}
