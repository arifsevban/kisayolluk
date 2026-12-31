use slint::ComponentHandle;

use crate::config::settings::Language;

slint::slint! {
    export component AboutWindow inherits Window {
        title: root.is_en ? "About Kısayolluk" : "Kısayolluk Hakkında";
        icon: @image-url("../../assets/icon.png");
        width: 320px;
        height: 390px;
        background: rgb(24, 25, 30);

        in property <string> version: "";
        in property <bool> is_en: false;

        callback close_clicked();

        VerticalLayout {
            padding-left: 28px;
            padding-right: 28px;
            padding-top: 26px;
            padding-bottom: 24px;
            spacing: 6px;
            alignment: center;

            HorizontalLayout {
                alignment: center;
                Image {
                    source: @image-url("../../assets/icon.png");
                    width: 68px;
                    height: 68px;
                }
            }

            Rectangle { height: 8px; }

            Text {
                text: "Kısayolluk";
                font-size: 21px;
                font-weight: 600;
                color: rgb(238, 239, 243);
                horizontal-alignment: center;
            }
            Text {
                text: "v" + root.version;
                font-size: 12px;
                color: rgb(124, 127, 140);
                horizontal-alignment: center;
            }
            Text {
                text: root.is_en
                    ? "Lightweight radial menu for\nquick image actions on Windows."
                    : "Windows'ta hızlı görsel işlemler için\nhafif radyal menü.";
                font-size: 12px;
                color: rgb(150, 153, 166);
                horizontal-alignment: center;
            }

            Rectangle { height: 12px; }

            Rectangle {
                height: 1px;
                background: rgba(255, 255, 255, 0.07);
            }

            Rectangle { height: 6px; }

            Text {
                text: "Arif S.";
                font-family: "Segoe Script";
                font-size: 25px;
                color: rgb(220, 222, 230);
                horizontal-alignment: center;
            }

            Rectangle { height: 14px; }

            HorizontalLayout {
                alignment: center;

                close-btn := Rectangle {
                    width: 96px;
                    height: 32px;
                    border-radius: 6px;
                    background: close-touch.has-hover ? rgb(44, 46, 54) : transparent;
                    border-width: 1px;
                    border-color: rgba(255, 255, 255, 0.14);

                    Text {
                        text: root.is_en ? "Close" : "Kapat";
                        font-size: 12.5px;
                        color: rgb(212, 214, 222);
                        horizontal-alignment: center;
                        vertical-alignment: center;
                    }

                    close-touch := TouchArea {
                        width: 100%;
                        height: 100%;
                        mouse-cursor: pointer;
                        clicked => { root.close_clicked(); }
                    }
                }
            }
        }
    }
}

pub struct AboutController {
    window: AboutWindow,
}

impl AboutController {
    pub fn new() -> Result<Self, slint::PlatformError> {
        let window = AboutWindow::new()?;
        window.set_version(env!("CARGO_PKG_VERSION").into());

        let win_weak = window.as_weak();
        window.on_close_clicked(move || {
            if let Some(win) = win_weak.upgrade() {
                let _ = win.hide();
            }
        });

        Ok(Self { window })
    }

    pub fn show(&self, lang: Language) {
        self.window.set_is_en(lang == Language::En);
        let _ = self.window.show();
    }
}
