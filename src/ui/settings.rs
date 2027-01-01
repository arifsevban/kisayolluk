use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;

use crate::config::settings::{AppSettings, CollisionStrategy, Language};
use crate::core::event_manager::AppEvent;

slint::slint! {
    // Flat, neutral settings UI: no glow, no tinted borders, no accent fills.

    component Divider inherits Rectangle {
        height: 1px;
        background: rgba(255, 255, 255, 0.07);
    }

    component SectionTitle inherits Text {
        font-size: 11px;
        font-weight: 600;
        color: rgb(130, 133, 146);
    }

    component Row inherits Rectangle {
        in property <string> label;
        in property <string> description: "";
        height: description != "" ? 48px : 40px;
        background: transparent;

        HorizontalLayout {
            alignment: space-between;
            spacing: 16px;

            VerticalLayout {
                alignment: center;
                spacing: 2px;

                Text {
                    text: root.label;
                    font-size: 13px;
                    color: rgb(225, 227, 233);
                }
                if root.description != "": Text {
                    text: root.description;
                    font-size: 11px;
                    color: rgb(124, 127, 140);
                }
            }

            VerticalLayout {
                alignment: center;
                @children
            }
        }
    }

    component Toggle inherits Rectangle {
        in-out property <bool> checked: false;
        width: 34px;
        height: 18px;
        border-radius: 9px;
        background: root.checked ? rgb(222, 224, 230) : rgb(56, 58, 67);

        touch := TouchArea {
            mouse-cursor: pointer;
            clicked => { root.checked = !root.checked; }
        }

        Rectangle {
            width: 12px;
            height: 12px;
            border-radius: 6px;
            y: 3px;
            x: root.checked ? 19px : 3px;
            background: root.checked ? rgb(28, 29, 35) : rgb(165, 168, 180);
        }
    }

    component Segment inherits TouchArea {
        in property <string> text;
        in property <bool> selected: false;
        mouse-cursor: pointer;

        Rectangle {
            border-radius: 5px;
            background: root.selected
                ? rgb(66, 68, 78)
                : (root.has-hover ? rgb(44, 46, 54) : transparent);

            Text {
                text: root.text;
                font-size: 12px;
                color: root.selected ? rgb(240, 241, 245) : rgb(160, 163, 176);
                horizontal-alignment: center;
                vertical-alignment: center;
            }
        }
    }

    component SegmentedBox inherits Rectangle {
        height: 28px;
        border-radius: 7px;
        background: rgb(36, 37, 44);
    }

    component Chip inherits TouchArea {
        in property <string> label;
        in property <bool> active: false;
        height: 24px;
        mouse-cursor: pointer;

        Rectangle {
            border-radius: 5px;
            background: root.active
                ? rgb(66, 68, 78)
                : (root.has-hover ? rgb(44, 46, 54) : transparent);
            border-width: 1px;
            border-color: root.active ? rgb(66, 68, 78) : rgba(255, 255, 255, 0.10);

            HorizontalLayout {
                padding-left: 9px;
                padding-right: 9px;
                Text {
                    text: root.label;
                    font-size: 11px;
                    color: root.active ? rgb(240, 241, 245) : rgb(160, 163, 176);
                    vertical-alignment: center;
                    horizontal-alignment: center;
                }
            }
        }
    }

    component RoundButton inherits TouchArea {
        in property <string> text;
        in property <bool> primary: false;
        height: 32px;
        mouse-cursor: pointer;

        Rectangle {
            border-radius: 6px;
            background: root.primary
                ? (root.has-hover ? rgb(244, 245, 248) : rgb(228, 230, 236))
                : (root.has-hover ? rgb(44, 46, 54) : transparent);
            border-width: root.primary ? 0px : 1px;
            border-color: rgba(255, 255, 255, 0.12);

            Text {
                text: root.text;
                font-size: 12.5px;
                font-weight: root.primary ? 600 : 400;
                color: root.primary ? rgb(24, 25, 30) : rgb(205, 207, 215);
                horizontal-alignment: center;
                vertical-alignment: center;
            }
        }
    }

    export component SettingsWindow inherits Window {
        title: root.is_en ? "Kısayolluk Settings" : "Kısayolluk Ayarları";
        icon: @image-url("../../assets/icon.png");
        width: 440px;
        height: 630px;
        background: rgb(24, 25, 30);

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
            padding-left: 24px;
            padding-right: 24px;
            padding-top: 20px;
            padding-bottom: 20px;
            spacing: 6px;

            Text {
                text: root.is_en ? "Settings" : "Ayarlar";
                font-size: 17px;
                font-weight: 600;
                color: rgb(238, 239, 243);
            }

            Rectangle { height: 8px; }

            // General
            SectionTitle { text: root.is_en ? "General" : "Genel"; }

            Row {
                label: root.is_en ? "Language" : "Dil";
                SegmentedBox {
                    width: 144px;
                    HorizontalLayout {
                        padding: 2px;
                        spacing: 2px;
                        Segment {
                            text: "Türkçe";
                            selected: !root.is_en;
                            clicked => { root.is_en = false; }
                        }
                        Segment {
                            text: "English";
                            selected: root.is_en;
                            clicked => { root.is_en = true; }
                        }
                    }
                }
            }
            Row {
                label: root.is_en ? "Enabled" : "Etkin";
                Toggle { checked <=> root.app_enabled; }
            }
            Row {
                label: root.is_en ? "Start with Windows" : "Windows ile başlat";
                Toggle { checked <=> root.start_with_windows; }
            }
            Row {
                label: root.is_en ? "Show tray icon" : "Tepsi simgesini göster";
                Toggle { checked <=> root.show_tray_icon; }
            }

            Divider {}

            // Shortcuts
            SectionTitle { text: root.is_en ? "Shortcuts" : "Kısayollar"; }

            Row {
                label: root.is_en ? "Middle click" : "Orta tuş";
                description: root.is_en
                    ? "Desktop: Middle click · Explorer: Shift + Middle click"
                    : "Masaüstü: Orta tık · Gezgin: Shift + Orta tık";
                Toggle { checked <=> root.middle_click_enabled; }
            }
            Row {
                label: root.is_en ? "Keyboard shortcut" : "Klavye kısayolu";
                Rectangle {
                    width: 150px;
                    height: 28px;
                    border-radius: 6px;
                    background: rgb(36, 37, 44);
                    border-width: 1px;
                    border-color: shortcut-input.has-focus
                        ? rgba(255, 255, 255, 0.35)
                        : rgba(255, 255, 255, 0.08);

                    shortcut-input := TextInput {
                        x: 9px;
                        width: parent.width - 18px;
                        height: parent.height;
                        text <=> root.global_shortcut;
                        font-size: 12px;
                        color: rgb(232, 234, 240);
                        vertical-alignment: center;
                        single-line: true;
                    }
                }
            }
            HorizontalLayout {
                spacing: 6px;
                alignment: end;
                Chip {
                    label: "Ctrl+Alt+Space";
                    active: root.global_shortcut == "Ctrl+Alt+Space";
                    clicked => { root.global_shortcut = "Ctrl+Alt+Space"; }
                }
                Chip {
                    label: "Alt+K";
                    active: root.global_shortcut == "Alt+K";
                    clicked => { root.global_shortcut = "Alt+K"; }
                }
                Chip {
                    label: "Ctrl+Shift+Q";
                    active: root.global_shortcut == "Ctrl+Shift+Q";
                    clicked => { root.global_shortcut = "Ctrl+Shift+Q"; }
                }
            }

            Divider {}

            // Output
            SectionTitle { text: root.is_en ? "Output" : "Çıktı"; }

            Row {
                label: root.is_en ? "JPEG quality" : "JPEG kalitesi";
                HorizontalLayout {
                    spacing: 10px;

                    Rectangle {
                        width: 120px;
                        height: 20px;
                        background: transparent;

                        q-touch := TouchArea {
                            mouse-cursor: pointer;
                            moved => {
                                if (self.pressed) {
                                    let ratio = Math.clamp((self.mouse-x / 1px) / 120.0, 0.0, 1.0);
                                    root.jpeg_quality = Math.round(10.0 + ratio * 90.0);
                                }
                            }
                            clicked => {
                                let ratio = Math.clamp((self.mouse-x / 1px) / 120.0, 0.0, 1.0);
                                root.jpeg_quality = Math.round(10.0 + ratio * 90.0);
                            }
                        }

                        Rectangle {
                            y: 8px;
                            width: 100%;
                            height: 4px;
                            border-radius: 2px;
                            background: rgb(56, 58, 67);

                            Rectangle {
                                width: parent.width * ((root.jpeg_quality - 10) / 90.0);
                                height: 100%;
                                border-radius: 2px;
                                background: rgb(205, 207, 215);
                            }
                        }
                    }

                    Text {
                        text: root.is_en ? root.jpeg_quality + "%" : "%" + root.jpeg_quality;
                        width: 36px;
                        font-size: 12.5px;
                        color: rgb(205, 207, 215);
                        vertical-alignment: center;
                        horizontal-alignment: right;
                    }
                }
            }
            Row {
                label: root.is_en ? "If file exists" : "Dosya varsa";
                SegmentedBox {
                    width: 224px;
                    HorizontalLayout {
                        padding: 2px;
                        spacing: 2px;
                        Segment {
                            text: root.is_en ? "Number" : "Numarala";
                            selected: root.collision_index == 0;
                            clicked => { root.collision_index = 0; }
                        }
                        Segment {
                            text: root.is_en ? "Replace" : "Değiştir";
                            selected: root.collision_index == 1;
                            clicked => { root.collision_index = 1; }
                        }
                        Segment {
                            text: root.is_en ? "Skip" : "Atla";
                            selected: root.collision_index == 2;
                            clicked => { root.collision_index = 2; }
                        }
                    }
                }
            }

            Rectangle { vertical-stretch: 1; }

            HorizontalLayout {
                alignment: end;
                spacing: 8px;

                RoundButton {
                    width: 80px;
                    text: root.is_en ? "Cancel" : "Vazgeç";
                    clicked => { root.cancel_clicked(); }
                }
                RoundButton {
                    width: 92px;
                    primary: true;
                    text: root.is_en ? "Save" : "Kaydet";
                    clicked => { root.save_clicked(); }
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
        self.window
            .set_collision_index(match current.conversion.collision_strategy {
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
