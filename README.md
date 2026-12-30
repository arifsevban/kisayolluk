# Kısayolluk

**Kısayolluk**, Windows 10/11 için Rust ve Slint ile geliştirilmiş, minimal ve hafif bir dairesel (radial) görsel işlem aracıdır. Masaüstü'nde veya Dosya Gezgini'nde seçili görseller üzerinde tek hareketle format dönüştürme, yapay zeka ile arka plan silme, boyutlandırma ve pano/düzenleme işlemleri yapmanızı sağlar.

---

## Özellikler
- **Minimal & Soft Arayüz** – Koyu mat tonlar, yumuşak kırmızımtrak vurgu (`#C2414B`), vektör ikonlar ve dosya bilgisi sunan merkez rozet.
- **Esnek Açılış Kısayolları** – Masaüstü / Dosya Gezgini'nde **Orta Fare Tuşu** ile veya sistem genelinde **`Ctrl + Alt + Space`** (Ayarlar'dan özelleştirilebilir) ile menüyü açıp kapatabilirsiniz.
- **Format Dönüştürme** – `PNG`, `JPG`, `WEBP`, `ICO` (otomatik ≤256×256 ölçeklemeli), `GIF`, `BMP` ve `TIFF` arasında anında dönüştürme.
- **Yapay Zeka ile Arka Plan Silme** – Hafif `u2netp.onnx` (~4.4 MB) modeli ilk kullanımda otomatik indirilir; yalnızca işlem anında yüklenip hemen bellekten bırakılır (boşta 0 ek RAM).
- **Hızlı Boyutlandırma** – `%75`, `%50`, `%25`, `1080p` ve `720p` ön ayarlarıyla Lanczos3 kalitesinde yeniden ölçekleme.
- **Hızlı Araçlar** – Görseli doğrudan Windows panosuna kopyalama (`CF_DIB`), tam dosya yolunu kopyalama, `90°` saat yönünde döndürme ve EXIF/meta veri temizleme.
- **DPI & Çoklu Monitör Uyumlu** – Yüksek DPI ölçeklemelerinde ve ekran kenarlarında menüyü çalışma alanı içinde tutar.
- **Sistem Tepsisi & Ayarlar** – Sağ alt köşeden etkinleştirme, Windows ile başlatma, kısayol değiştirme, JPEG kalitesi ve çakışma stratejisi ayarları.

---

## Kurulum ve Derleme
1. **Gereksinimler**
   - Windows 10 veya 11 (64-bit)
   - Rust (stable) – https://rustup.rs
2. **Derleme**
   ```powershell
   cargo build --release
   ```
   Çalıştırılabilir dosya `target\release\kisayolluk.exe` konumunda oluşur.

---

## Kullanım
1. Dosya Gezgini'nde veya Masaüstü'nde bir görseli **sol tık** ile seçin.
2. **Orta fare tuşuna** basın veya **`Ctrl + Alt + Space`** kısayolunu kullanın.
3. Dairesel menüden işlemi seçin:
   - **Üst (`Dönüştür`)** → Hedef formatı seçin (`PNG`, `JPG`, `WEBP`, `ICO`, `GIF`, `BMP`, `TIFF`).
   - **Sağ (`Arka Plan`)** → Şeffaf arka planlı `<dosya>_nobg.png` oluşturur.
   - **Alt (`Boyutlandır`)** → Ölçek ön ayarını seçin (`%75`, `%50`, `%25`, `1080p`, `720p`).
   - **Sol (`Araçlar`)** → Panoya görsel kopyala, dosya yolunu kopyala, `90°` döndür veya EXIF temizle.
4. Menüyü kapatmak için dışına tıklayın, `Esc` tuşuna basın veya açılış kısayolunu tekrar kullanın.

---

## Testler
```powershell
cargo test
```

---

## Lisans

[MIT License](LICENSE) — *Arif S.*
