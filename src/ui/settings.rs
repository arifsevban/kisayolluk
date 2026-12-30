use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use slint::ComponentHandle;

use crate::config::settings::{AppSettings, CollisionStrategy, Language};
use crate::core::event_manager::AppEvent;

slint::slint! {
    component SoftSwitch inherits Rectangle {
        in property <string> label;
        in property <string> description: "";
        in-out property <bool> checked: false;

        height: description != "" ? 42px : 32px;
        background: transparent;

        row-touch := TouchArea {
            mouse-cursor: pointer;
            clicked => { root.checked = !root.checked; }
        }

        HorizontalLayout {
            alignment: space-between;
            spacing: 12px;

            VerticalLayout {
                alignment: center;
                spacing: 2px;

                Text {
                    text: root.label;
                    font-size: 12.5px;
                    font-weight: 500;
                    color: rgb(235, 236, 241);
                }
                if root.description != "": Text {
                    text: root.description;
                    font-size: 10px;
                    color: rgb(138, 141, 154);
                }
            }

            VerticalLayout {
                alignment: center;
                Rectangle {
                    width: 38px;
                    height: 21px;
                    border-radius: 10.5px;
                    background: root.checked
                        ? rgb(194, 65, 75)
                        : rgba(255, 255, 255, 0.10);
                    border-width: 1px;
                    border-color: root.checked
                        ? rgba(235, 130, 138, 0.55)
                        : rgba(255, 255, 255, 0.08);

                    Rectangle {
                        width: 15px;
                        height: 15px;
                        border-radius: 7.5px;
                        y: 3px;
                        x: root.checked ? 20px : 3px;
                        background: rgb(248, 248, 250);
                    }
                }
            }
        }
    }

    component ShortcutChip inherits TouchArea {
        in property <string> label;
        in property <bool> active: false;
        height: 26px;
        mouse-cursor: pointer;

        Rectangle {
            border-radius: 13px;
            background: root.active
                ? rgba(194, 65, 75, 0.28)
                : (root.has-hover ? rgba(255, 255, 255, 0.09) : rgba(255, 255, 255, 0.04));
            border-width: 1px;
            border-color: root.active
                ? rgba(224, 108, 117, 0.55)
                : rgba(255, 255, 255, 0.08);

            HorizontalLayout {
                padding-left: 10px;
                padding-right: 10px;
                Text {
                    text: root.label;
                    font-size: 10.5px;
                    font-weight: 500;
                    color: root.active ? rgb(245, 170, 176) : rgb(188, 191, 202);
                    vertical-alignment: center;
                    horizontal-alignment: center;
                }
            }
        }
    }

    export component SettingsWindow inherits Window {
        title: root.is_en ? "Kısayolluk Settings" : "Kısayolluk Ayarları";
        width: 460px;
        height: 590px;
        background: rgb(20, 21, 26);

        in-out property <bool> is_en: false;
        in-out property <bool> start_with_windows: false;
        in-out property <bool> app_enabled: true;
        in-out property <bool> show_tray_icon: true;
        in-out property <bool> middle_click_enabled: true;
        in-out property <string> global_shortcut: "Ctrl+Alt+Space";
        in-out property <int> jpeg_quality: 90;
        // 0 = AddSuffix, 1 = Overwrite, 2 = Skip
        in-out property <int> collision_index: 0;

        callback save_clicked();
        callback cancel_clicked();

        VerticalLayout {
            padding: 22px;
            spacing: 14px;

            // Minimal Header
            HorizontalLayout {
                spacing: 12px;
                Rectangle {
                    width: 36px;
                    height: 36px;
                    border-radius: 11px;
                    background: rgba(194, 65, 75, 0.18);
                    border-width: 1px;
                    border-color: rgba(224, 108, 117, 0.35);

                    Path {
                        width: 18px;
                        height: 18px;
                        x: 9px;
                        y: 9px;
                        viewbox-x: 0;
                        viewbox-y: 0;
                        viewbox-width: 24;
                        viewbox-height: 24;
                        commands: "M 5 7 L 19 7 M 5 12 L 19 12 M 5 17 L 19 17 M 9 5 L 9 9 M 15 10 L 15 14 M 11 15 L 11 19";
                        fill: transparent;
                        stroke: rgb(238, 138, 145);
                        stroke-width: 1.8px;
                        stroke-line-cap: round;
                        stroke-line-join: round;
                    }
                }
                VerticalLayout {
                    alignment: center;
                    spacing: 2px;
                    Text {
                        text: "Kısayolluk";
                        font-size: 16px;
                        font-weight: 700;
                        color: rgb(242, 243, 246);
                    }
                    Text {
                        text: root.is_en
                            ? "Lightweight local radial image utility"
                            : "Hafif, minimal ve yerel görsel işlem aracı";
                        font-size: 11px;
                        color: rgb(142, 145, 158);
                    }
                }
            }

            // Section 1: General
            Rectangle {
                background: rgb(28, 29, 35);
                border-radius: 14px;
                border-width: 1px;
                border-color: rgba(255, 255, 255, 0.06);

                VerticalLayout {
                    padding: 14px;
                    spacing: 8px;

                    Text {
                        text: root.is_en ? "GENERAL" : "GENEL";
                        font-size: 10px;
                        font-weight: 700;
                        letter-spacing: 0.8px;
                        color: rgb(142, 145, 158);
                    }

                    // Language selector
                    HorizontalLayout {
                        alignment: space-between;
                        spacing: 10px;

                        Text {
                            text: root.is_en ? "Language" : "Dil";
                            font-size: 12.5px;
                            font-weight: 500;
                            color: rgb(235, 236, 241);
                            vertical-alignment: center;
                        }

                        Rectangle {
                            width: 148px;
                            height: 28px;
                            border-radius: 9px;
                            background: rgb(20, 21, 26);
                            border-width: 1px;
                            border-color: rgba(255, 255, 255, 0.06);

                            HorizontalLayout {
                                padding: 3px;
                                spacing: 3px;

                                lang-tr := TouchArea {
                                    mouse-cursor: pointer;
                                    clicked => { root.is_en = false; }
                                    Rectangle {
                                        border-radius: 6px;
                                        background: !root.is_en
                                            ? rgb(194, 65, 75)
                                            : (lang-tr.has-hover ? rgba(255, 255, 255, 0.06) : transparent);
                                        Text {
                                            text: "Türkçe";
                                            font-size: 10.5px;
                                            font-weight: !root.is_en ? 600 : 400;
                                            color: !root.is_en ? rgb(255, 248, 249) : rgb(168, 171, 184);
                                            horizontal-alignment: center;
                                            vertical-alignment: center;
                                        }
                                    }
                                }

                                lang-en := TouchArea {
                                    mouse-cursor: pointer;
                                    clicked => { root.is_en = true; }
                                    Rectangle {
                                        border-radius: 6px;
                                        background: root.is_en
                                            ? rgb(194, 65, 75)
                                            : (lang-en.has-hover ? rgba(255, 255, 255, 0.06) : transparent);
                                        Text {
                                            text: "English";
                                            font-size: 10.5px;
                                            font-weight: root.is_en ? 600 : 400;
                                            color: root.is_en ? rgb(255, 248, 249) : rgb(168, 171, 184);
                                            horizontal-alignment: center;
                                            vertical-alignment: center;
                                        }
                                    }
                                }
                            }
                        }
                    }

                    SoftSwitch {
                        label: root.is_en ? "Enable Kısayolluk" : "Kısayolluk Etkin";
                        checked <=> root.app_enabled;
                    }

                    SoftSwitch {
                        label: root.is_en ? "Start with Windows" : "Windows ile Başlat";
                        checked <=> root.start_with_windows;
                    }

                    SoftSwitch {
                        label: root.is_en ? "Show Tray Icon" : "Sistem Tepsisi Simgesi";
                        checked <=> root.show_tray_icon;
                    }
                }
            }

            // Section 2: Trigger Shortcut
            Rectangle {
                background: rgb(28, 29, 35);
                border-radius: 14px;
                border-width: 1px;
                border-color: rgba(255, 255, 255, 0.06);

                VerticalLayout {
                    padding: 14px;
                    spacing: 10px;

                    Text {
                        text: root.is_en ? "TRIGGER SHORTCUT" : "MENÜ AÇILIŞ KISAYOLU";
                        font-size: 10px;
                        font-weight: 700;
                        letter-spacing: 0.8px;
                        color: rgb(142, 145, 158);
                    }

                    SoftSwitch {
                        label: root.is_en ? "Open with Middle Click" : "Orta Fare Tuşu ile Aç";
                        description: root.is_en
                            ? "On selected file in Explorer or Desktop"
                            : "Masaüstü ve Dosya Gezgini'nde seçili dosyada";
                        checked <=> root.middle_click_enabled;
                    }

                    HorizontalLayout {
                        spacing: 10px;
                        alignment: space-between;

                        Text {
                            text: root.is_en ? "Keyboard Shortcut" : "Klavye Kısayolu";
                            font-size: 12.5px;
                            font-weight: 500;
                            color: rgb(235, 236, 241);
                            vertical-alignment: center;
                        }

                        Rectangle {
                            width: 172px;
                            height: 30px;
                            border-radius: 9px;
                            background: rgb(20, 21, 26);
                            border-width: 1px;
                            border-color: shortcut-input.has-focus
                                ? rgba(224, 108, 117, 0.65)
                                : rgba(255, 255, 255, 0.10);

                            shortcut-input := TextInput {
                                x: 10px;
                                width: parent.width - 20px;
                                height: parent.height;
                                text <=> root.global_shortcut;
                                font-size: 12px;
                                color: rgb(238, 239, 244);
                                vertical-alignment: center;
                                single-line: true;
                            }
                        }
                    }

                    HorizontalLayout {
                        spacing: 6px;
                        alignment: end;

                        ShortcutChip {
                            label: "Ctrl+Alt+Space";
                            active: root.global_shortcut == "Ctrl+Alt+Space";
                            clicked => { root.global_shortcut = "Ctrl+Alt+Space"; }
                        }
                        ShortcutChip {
                            label: "Alt+K";
                            active: root.global_shortcut == "Alt+K";
                            clicked => { root.global_shortcut = "Alt+K"; }
                        }
                        ShortcutChip {
                            label: "Ctrl+Shift+Q";
                            active: root.global_shortcut == "Ctrl+Shift+Q";
                            clicked => { root.global_shortcut = "Ctrl+Shift+Q"; }
                        }
                    }
                }
            }

            // Section 3: Image Processing
            Rectangle {
                background: rgb(28, 29, 35);
                border-radius: 14px;
                border-width: 1px;
                border-color: rgba(255, 255, 255, 0.06);

                VerticalLayout {
                    padding: 14px;
                    spacing: 12px;

                    Text {
                        text: root.is_en ? "IMAGE ACTIONS" : "GÖRSEL İŞLEMLER";
                        font-size: 10px;
                        font-weight: 700;
                        letter-spacing: 0.8px;
                        color: rgb(142, 145, 158);
                    }

                    // JPEG Quality Control
                    HorizontalLayout {
                        alignment: space-between;
                        spacing: 10px;

                        Text {
                            text: root.is_en ? "JPEG Quality" : "JPEG Kalitesi";
                            font-size: 12.5px;
                            font-weight: 500;
                            color: rgb(235, 236, 241);
                            vertical-alignment: center;
                        }

                        HorizontalLayout {
                            spacing: 8px;
                            alignment: end;

                            minus-touch := TouchArea {
                                width: 24px;
                                height: 24px;
                                mouse-cursor: pointer;
                                clicked => {
                                    root.jpeg_quality = Math.max(10, root.jpeg_quality - 5);
                                }
                                Rectangle {
                                    border-radius: 7px;
                                    background: minus-touch.has-hover
                                        ? rgba(255, 255, 255, 0.12)
                                        : rgba(255, 255, 255, 0.06);
                                    Text {
                                        text: "−";
                                        font-size: 13px;
                                        color: rgb(228, 230, 236);
                                        horizontal-alignment: center;
                                        vertical-alignment: center;
                                    }
                                }
                            }

                            Rectangle {
                                width: 112px;
                                height: 24px;
                                background: transparent;

                                q-touch := TouchArea {
                                    mouse-cursor: pointer;
                                    moved => {
                                        if (self.pressed) {
                                            let ratio = Math.clamp((self.mouse-x / 1px) / 112.0, 0.0, 1.0);
                                            root.jpeg_quality = Math.round(10.0 + ratio * 90.0);
                                        }
                                    }
                                    clicked => {
                                        let ratio = Math.clamp((self.mouse-x / 1px) / 112.0, 0.0, 1.0);
                                        root.jpeg_quality = Math.round(10.0 + ratio * 90.0);
                                    }
                                }

                                Rectangle {
                                    y: 9px;
                                    width: 100%;
                                    height: 6px;
                                    border-radius: 3px;
                                    background: rgba(255, 255, 255, 0.09);

                                    Rectangle {
                                        width: parent.width * ((root.jpeg_quality - 10) / 90.0);
                                        height: 100%;
                                        border-radius: 3px;
                                        background: rgb(194, 65, 75);
                                    }
                                }
                            }

                            plus-touch := TouchArea {
                                width: 24px;
                                height: 24px;
                                mouse-cursor: pointer;
                                clicked => {
                                    root.jpeg_quality = Math.min(100, root.jpeg_quality + 5);
                                }
                                Rectangle {
                                    border-radius: 7px;
                                    background: plus-touch.has-hover
                                        ? rgba(255, 255, 255, 0.12)
                                        : rgba(255, 255, 255, 0.06);
                                    Text {
                                        text: "+";
                                        font-size: 13px;
                                        color: rgb(228, 230, 236);
                                        horizontal-alignment: center;
                                        vertical-alignment: center;
                                    }
                                }
                            }

                            Text {
                                text: root.is_en
                                    ? root.jpeg_quality + "%"
                                    : "%" + root.jpeg_quality;
                                width: 34px;
                                font-size: 12px;
                                font-weight: 600;
                                color: rgb(238, 150, 156);
                                vertical-alignment: center;
                                horizontal-alignment: right;
                            }
                        }
                    }

                    // Collision Strategy Segmented Control
                    HorizontalLayout {
                        alignment: space-between;
                        spacing: 10px;

                        Text {
                            text: root.is_en ? "If File Exists" : "Çakışma Durumu";
                            font-size: 12.5px;
                            font-weight: 500;
                            color: rgb(235, 236, 241);
                            vertical-alignment: center;
                        }

                        Rectangle {
                            height: 30px;
                            width: 244px;
                            border-radius: 10px;
                            background: rgb(20, 21, 26);
                            border-width: 1px;
                            border-color: rgba(255, 255, 255, 0.06);

                            HorizontalLayout {
                                padding: 3px;
                                spacing: 3px;

                                seg0 := TouchArea {
                                    mouse-cursor: pointer;
                                    clicked => { root.collision_index = 0; }
                                    Rectangle {
                                        border-radius: 7px;
                                        background: root.collision_index == 0
                                            ? rgb(194, 65, 75)
                                            : (seg0.has-hover ? rgba(255, 255, 255, 0.06) : transparent);
                                        Text {
                                            text: root.is_en ? "Suffix" : "Numaralandır";
                                            font-size: 10.5px;
                                            font-weight: root.collision_index == 0 ? 600 : 400;
                                            color: root.collision_index == 0 ? rgb(255, 248, 249) : rgb(168, 171, 184);
                                            horizontal-alignment: center;
                                            vertical-alignment: center;
                                        }
                                    }
                                }

                                seg1 := TouchArea {
                                    mouse-cursor: pointer;
                                    clicked => { root.collision_index = 1; }
                                    Rectangle {
                                        border-radius: 7px;
                                        background: root.collision_index == 1
                                            ? rgb(194, 65, 75)
                                            : (seg1.has-hover ? rgba(255, 255, 255, 0.06) : transparent);
                                        Text {
                                            text: root.is_en ? "Overwrite" : "Üzerine Yaz";
                                            font-size: 10.5px;
                                            font-weight: root.collision_index == 1 ? 600 : 400;
                                            color: root.collision_index == 1 ? rgb(255, 248, 249) : rgb(168, 171, 184);
                                            horizontal-alignment: center;
                                            vertical-alignment: center;
                                        }
                                    }
                                }

                                seg2 := TouchArea {
                                    mouse-cursor: pointer;
                                    clicked => { root.collision_index = 2; }
                                    Rectangle {
                                        border-radius: 7px;
                                        background: root.collision_index == 2
                                            ? rgb(194, 65, 75)
                                            : (seg2.has-hover ? rgba(255, 255, 255, 0.06) : transparent);
                                        Text {
                                            text: root.is_en ? "Skip" : "Atla";
                                            font-size: 10.5px;
                                            font-weight: root.collision_index == 2 ? 600 : 400;
                                            color: root.collision_index == 2 ? rgb(255, 248, 249) : rgb(168, 171, 184);
                                            horizontal-alignment: center;
                                            vertical-alignment: center;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Bottom Action Bar
            HorizontalLayout {
                alignment: end;
                spacing: 10px;

                cancel-btn := TouchArea {
                    width: 86px;
                    height: 34px;
                    mouse-cursor: pointer;
                    clicked => { root.cancel_clicked(); }

                    Rectangle {
                        border-radius: 10px;
                        background: cancel-btn.has-hover
                            ? rgba(255, 255, 255, 0.09)
                            : rgba(255, 255, 255, 0.04);
                        border-width: 1px;
                        border-color: rgba(255, 255, 255, 0.08);

                        Text {
                            text: root.is_en ? "Cancel" : "Vazgeç";
                            font-size: 12px;
                            font-weight: 500;
                            color: rgb(206, 209, 220);
                            horizontal-alignment: center;
                            vertical-alignment: center;
                        }
                    }
                }

                save-btn := TouchArea {
                    width: 132px;
                    height: 34px;
                    mouse-cursor: pointer;
                    clicked => { root.save_clicked(); }

                    Rectangle {
                        border-radius: 10px;
                        background: save-btn.has-hover
                            ? rgb(208, 76, 86)
                            : rgb(194, 65, 75);
                        border-width: 1px;
                        border-color: rgba(235, 130, 138, 0.45);

                        Text {
                            text: root.is_en ? "Save & Apply" : "Kaydet ve Uygula";
                            font-size: 12px;
                            font-weight: 600;
                            color: rgb(255, 248, 249);
                            horizontal-alignment: center;
                            vertical-alignment: center;
                        }
                    }
                }
            }
        }
    }
}

pub struct SettingsController {
    window: SettingsWindow,
    base_settings: Rc<RefCell<AppSettings>>,
}

impl SettingsController {
    pub fn new(event_sender: Sender<AppEvent>) -> Result<Self, slint::PlatformError> {
        let window = SettingsWindow::new()?;
        let base_settings = Rc::new(RefCell::new(AppSettings::default()));

        let win_weak = window.as_weak();
        let sender_clone = event_sender.clone();
        let base_ref = base_settings.clone();
        window.on_save_clicked(move || {
            if let Some(win) = win_weak.upgrade() {
                let mut settings = base_ref.borrow().clone();
                settings.general.language = if win.get_is_en() {
                    Language::En
                } else {
                    Language::Tr
                };
                settings.general.start_with_windows = win.get_start_with_windows();
                settings.general.enabled = win.get_app_enabled();
                settings.general.show_tray_icon = win.get_show_tray_icon();
                settings.shortcuts.middle_click_enabled = win.get_middle_click_enabled();
                settings.shortcuts.global_shortcut = win.get_global_shortcut().to_string();
                settings.conversion.jpeg_quality = (win.get_jpeg_quality() as u8).clamp(10, 100);
                settings.conversion.collision_strategy = match win.get_collision_index() {
                    1 => CollisionStrategy::Overwrite,
                    2 => CollisionStrategy::Skip,
                    _ => CollisionStrategy::AddSuffix,
                };

                *base_ref.borrow_mut() = settings.clone();
                let _ = sender_clone.send(AppEvent::SettingsUpdated(settings));
                let _ = win.hide();
            }
        });

        let win_weak = window.as_weak();
        window.on_cancel_clicked(move || {
            if let Some(win) = win_weak.upgrade() {
                let _ = win.hide();
            }
        });

        Ok(Self {
            window,
            base_settings,
        })
    }

    pub fn show(&self, current: &AppSettings) {
        *self.base_settings.borrow_mut() = current.clone();

        self.window
            .set_is_en(current.general.language == Language::En);
        self.window
            .set_start_with_windows(current.general.start_with_windows);
        self.window.set_app_enabled(current.general.enabled);
        self.window
            .set_show_tray_icon(current.general.show_tray_icon);
        self.window
            .set_middle_click_enabled(current.shortcuts.middle_click_enabled);
        self.window
            .set_global_shortcut(current.shortcuts.global_shortcut.clone().into());
        self.window
            .set_jpeg_quality(current.conversion.jpeg_quality as i32);
        self.window.set_collision_index(match current.conversion.collision_strategy {
            CollisionStrategy::AddSuffix => 0,
            CollisionStrategy::Overwrite => 1,
            CollisionStrategy::Skip => 2,
        });

        let _ = self.window.show();
    }

    pub fn hide(&self) {
        let _ = self.window.hide();
    }
}
