use std::path::Path;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_RGB};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{CF_DIB, CF_UNICODETEXT};

use crate::conversion::image_converter::ImageConverter;

/// Copies UTF-16 text into the Windows clipboard.
pub fn copy_text_to_clipboard(text: &str) -> Result<(), String> {
    let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = utf16.len() * std::mem::size_of::<u16>();

    unsafe {
        open_clipboard_with_retry()?;

        let result = (|| {
            let _ = EmptyClipboard();

            let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len).map_err(|e| {
                format!(
                    "{}: {}",
                    crate::i18n::tr_current(
                        "Pano belleği ayrılamadı",
                        "Failed to allocate clipboard memory"
                    ),
                    e
                )
            })?;

            let ptr = GlobalLock(hmem) as *mut u16;
            if ptr.is_null() {
                let _ = GlobalFree(Some(hmem));
                return Err(crate::i18n::tr_current(
                    "Pano belleği kilitlenemedi.",
                    "Failed to lock clipboard memory.",
                )
                .to_string());
            }

            std::ptr::copy_nonoverlapping(utf16.as_ptr(), ptr, utf16.len());
            let _ = GlobalUnlock(hmem);

            if SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(hmem.0))).is_err() {
                let _ = GlobalFree(Some(hmem));
                return Err(crate::i18n::tr_current(
                    "Metin panoya yazılamadı.",
                    "Failed to write text to clipboard.",
                )
                .to_string());
            }

            Ok(())
        })();

        let _ = CloseClipboard();
        result
    }
}

/// Decodes an image file and copies it to the Windows clipboard as a 32-bit bottom-up CF_DIB.
pub fn copy_image_to_clipboard(source_path: &Path) -> Result<(), String> {
    let img = ImageConverter::decode_image(source_path)?;
    let rgb = ImageConverter::composite_on_background(&img, [255, 255, 255]);
    let width = rgb.width();
    let height = rgb.height();

    let header_size = std::mem::size_of::<BITMAPINFOHEADER>();
    let pixel_bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| {
            crate::i18n::tr_current(
                "Görsel pano için çok büyük.",
                "Image is too large for clipboard.",
            )
            .to_string()
        })?;
    let total_size = header_size + pixel_bytes;

    let header = BITMAPINFOHEADER {
        biSize: header_size as u32,
        biWidth: width as i32,
        biHeight: height as i32, // Positive = bottom-up DIB
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        biSizeImage: pixel_bytes as u32,
        biXPelsPerMeter: 0,
        biYPelsPerMeter: 0,
        biClrUsed: 0,
        biClrImportant: 0,
    };

    unsafe {
        open_clipboard_with_retry()?;

        let result = (|| {
            let _ = EmptyClipboard();

            let hmem: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, total_size)
                .map_err(|e| format!("Pano belleği ayrılamadı: {}", e))?;

            let ptr = GlobalLock(hmem) as *mut u8;
            if ptr.is_null() {
                let _ = GlobalFree(Some(hmem));
                return Err("Pano belleği kilitlenemedi.".to_string());
            }

            std::ptr::copy_nonoverlapping(
                &header as *const BITMAPINFOHEADER as *const u8,
                ptr,
                header_size,
            );

            let mut dst = ptr.add(header_size);
            // Write bottom-up BGRA rows
            for y in (0..height).rev() {
                for x in 0..width {
                    let p = rgb.get_pixel(x, y);
                    *dst = p[2]; // B
                    *dst.add(1) = p[1]; // G
                    *dst.add(2) = p[0]; // R
                    *dst.add(3) = 255; // A
                    dst = dst.add(4);
                }
            }

            let _ = GlobalUnlock(hmem);

            if SetClipboardData(CF_DIB.0 as u32, Some(HANDLE(hmem.0))).is_err() {
                let _ = GlobalFree(Some(hmem));
                return Err("Görsel panoya yazılamadı.".to_string());
            }

            Ok(())
        })();

        let _ = CloseClipboard();
        result
    }
}

unsafe fn open_clipboard_with_retry() -> Result<(), String> {
    for _ in 0..5 {
        if OpenClipboard(None).is_ok() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    Err("Windows panosu şu anda başka bir uygulama tarafından kullanılıyor.".to_string())
}
