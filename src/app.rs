use std::sync::mpsc::Sender;
use std::thread;
use std::time::Instant;

use crate::config::persistence::save_settings;
use crate::config::settings::AppSettings;
use crate::conversion::bg_remover::BgRemover;
use crate::conversion::engine::ConversionEngine;
use crate::conversion::image_tools::ImageTools;
use crate::core::app_state::AppState;
use crate::core::event_manager::{AppEvent, EventSender};
use crate::files::resolver::{resolve_selected_file, FileResolverResult};
use crate::i18n::Strings;
use crate::platform::windows::clipboard;
use crate::platform::windows::mouse_hook;
use crate::system::keyboard::KeyboardManager;
use crate::system::mouse::MouseManager;
use crate::system::notifications::NotificationManager;
use crate::system::startup::set_startup;
use crate::system::tray::{SystemTray, TrayCommand};
use crate::ui::about::AboutController;
use crate::ui::radial_menu::RadialMenuController;
use crate::ui::settings::SettingsController;

pub struct KisayollukApp {
    state: AppState,
    radial_ui: RadialMenuController,
    settings_ui: SettingsController,
    about_ui: AboutController,
    mouse_mgr: MouseManager,
    keyboard_mgr: KeyboardManager,
    tray: Option<SystemTray>,
    event_sender: EventSender,
    raw_sender: Sender<AppEvent>,
    last_click_pos: (i32, i32),
}

impl KisayollukApp {
    fn spawn_hotkey_manager(
        keyboard_mgr: &mut KeyboardManager,
        hotkey: &str,
        raw_sender: &Sender<AppEvent>,
    ) -> Result<(), String> {
        let (kb_tx, kb_rx) = std::sync::mpsc::channel();
        keyboard_mgr.start(hotkey, kb_tx)?;

        if !hotkey.trim().is_empty() {
            let es_kb = raw_sender.clone();
            thread::spawn(move || {
                while let Ok(()) = kb_rx.recv() {
                    if es_kb.send(AppEvent::HotkeyTriggered).is_err() {
                        break;
                    }
                }
            });
        }
        Ok(())
    }

    fn spawn_tray(
        raw_sender: &Sender<AppEvent>,
        enabled: bool,
        language: crate::config::settings::Language,
    ) -> Option<SystemTray> {
        let (tray_tx, tray_rx) = std::sync::mpsc::channel();
        match SystemTray::new(tray_tx) {
            Ok(t) => {
                t.set_enabled(enabled);
                t.set_language(language);
                let es_tray = raw_sender.clone();
                thread::spawn(move || {
                    while let Ok(cmd) = tray_rx.recv() {
                        let ev = match cmd {
                            TrayCommand::ToggleEnabled => AppEvent::ToggleEnabled,
                            TrayCommand::OpenSettings => AppEvent::OpenSettings,
                            TrayCommand::About => AppEvent::ShowAbout,
                            TrayCommand::Exit => AppEvent::ExitApp,
                        };
                        if es_tray.send(ev).is_err() {
                            break;
                        }
                    }
                });
                Some(t)
            }
            Err(e) => {
                eprintln!("Sistem tepsisi başlatılamadı: {}", e);
                None
            }
        }
    }

    pub fn new(settings: AppSettings, event_sender: Sender<AppEvent>) -> Result<Self, String> {
        crate::i18n::set_current_language(settings.general.language);
        let app_state = AppState::new(settings.clone());
        let es = EventSender::new(event_sender.clone());

        let radial_ui = RadialMenuController::new(event_sender.clone()).map_err(|e| {
            format!(
                "{}: {}",
                crate::i18n::tr_current(
                    "Radial UI başlatılamadı",
                    "Failed to initialize Radial UI"
                ),
                e
            )
        })?;
        radial_ui.set_language(settings.general.language);

        let settings_ui = SettingsController::new(event_sender.clone()).map_err(|e| {
            format!(
                "{}: {}",
                crate::i18n::tr_current(
                    "Settings UI başlatılamadı",
                    "Failed to initialize Settings UI"
                ),
                e
            )
        })?;

        let about_ui = AboutController::new().map_err(|e| {
            format!(
                "{}: {}",
                crate::i18n::tr_current("About UI başlatılamadı", "Failed to initialize About UI"),
                e
            )
        })?;

        let mut mouse_mgr = MouseManager::new();
        let es_mouse = event_sender.clone();
        let (mouse_tx, mouse_rx) = std::sync::mpsc::channel();
        mouse_mgr.start(mouse_tx).map_err(|e| {
            format!(
                "{}: {}",
                crate::i18n::tr_current(
                    "Mouse yöneticisi başlatılamadı",
                    "Failed to start mouse manager"
                ),
                e
            )
        })?;
        mouse_mgr.set_enabled(settings.general.enabled);
        mouse_mgr.set_middle_click_enabled(settings.shortcuts.middle_click_enabled);

        thread::spawn(move || {
            while let Ok(event) = mouse_rx.recv() {
                match event {
                    mouse_hook::MouseEvent::MiddleClick { x, y } => {
                        let _ = es_mouse.send(AppEvent::MiddleClick { x, y });
                    }
                    mouse_hook::MouseEvent::OutsideClick => {
                        let _ = es_mouse.send(AppEvent::CloseMenu);
                    }
                }
            }
        });

        let mut keyboard_mgr = KeyboardManager::new();
        if let Err(e) = Self::spawn_hotkey_manager(
            &mut keyboard_mgr,
            &settings.shortcuts.global_shortcut,
            &event_sender,
        ) {
            eprintln!("Klavye kısayolu kaydedilemedi: {}", e);
        }

        let tray = if settings.general.show_tray_icon {
            Self::spawn_tray(
                &event_sender,
                settings.general.enabled,
                settings.general.language,
            )
        } else {
            None
        };

        Ok(Self {
            state: app_state,
            radial_ui,
            settings_ui,
            about_ui,
            mouse_mgr,
            keyboard_mgr,
            tray,
            event_sender: es,
            raw_sender: event_sender,
            last_click_pos: (400, 300),
        })
    }

    fn trigger_menu_at(&mut self, x: i32, y: i32) {
        self.last_click_pos = (x, y);

        if !self.state.is_enabled() {
            return;
        }

        unsafe {
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
        }

        self.radial_ui.hide();

        let es_clone = self.event_sender.clone();
        thread::spawn(move || {
            let resolution = resolve_selected_file();
            es_clone.send(AppEvent::FileResolved { resolution, x, y });
        });
    }

    fn close_menu_immediately(&mut self) {
        self.state.set_menu_open(false);
        mouse_hook::set_menu_closed();
        self.radial_ui.hide();
    }

    pub fn handle_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::MiddleClick { x, y } => {
                self.trigger_menu_at(x, y);
            }

            AppEvent::HotkeyTriggered => {
                if !self.state.is_enabled() {
                    return;
                }
                if self.state.is_menu_open() {
                    self.close_menu_immediately();
                    return;
                }
                let (x, y) = mouse_hook::get_cursor_position();
                self.trigger_menu_at(x, y);
            }

            AppEvent::FileResolved { resolution, x, y } => {
                let s = Strings::new(self.state.get_settings().general.language);
                match resolution {
                    FileResolverResult::Selected(ctx) => {
                        if ctx.is_directory {
                            self.radial_ui
                                .show_toast(s.folder_selected(), true, false, x, y);
                            return;
                        }

                        if ctx.format.is_none() {
                            self.radial_ui.show_toast(
                                &s.unsupported_format(&ctx.extension),
                                true,
                                false,
                                x,
                                y,
                            );
                            return;
                        }

                        self.state.set_active_file(Some(ctx.clone()));
                        self.state.set_menu_open(true);
                        self.radial_ui.show_menu(&ctx, x, y);
                    }
                    FileResolverResult::NoSelection => {
                        self.radial_ui
                            .show_toast(s.no_selection(), true, false, x, y);
                    }
                    FileResolverResult::MultipleSelection(count) => {
                        self.radial_ui
                            .show_toast(&s.multiple_selection(count), true, false, x, y);
                    }
                    FileResolverResult::UnsupportedApp => {
                        self.radial_ui
                            .show_toast(s.unsupported_app(), true, false, x, y);
                    }
                    FileResolverResult::Error(err) => {
                        self.radial_ui.show_toast(&err, true, false, x, y);
                    }
                }
            }

            AppEvent::ConvertRequested { target_format } => {
                self.close_menu_immediately();

                if let Some(file) = self.state.get_active_file() {
                    let settings = self.state.get_settings();
                    let event_sender = self.event_sender.clone();
                    let state = self.state.clone();
                    let source_path = file.path.clone();

                    thread::spawn(move || {
                        let start_time = Instant::now();
                        match ConversionEngine::execute_conversion(
                            &source_path,
                            target_format,
                            &settings,
                        ) {
                            Ok(output_path) => {
                                state.set_last_output_path(Some(output_path.clone()));
                                println!(
                                    "Dönüştürme tamamlandı ({} ms): {}",
                                    start_time.elapsed().as_millis(),
                                    output_path.display()
                                );
                            }
                            Err(err) => {
                                eprintln!("Dönüştürme başarısız: {}", err);
                                let s = Strings::new(settings.general.language);
                                event_sender.send(AppEvent::ShowToast {
                                    message: s.err_convert(&err),
                                    is_error: true,
                                });
                            }
                        }
                    });
                }
            }

            AppEvent::RemoveBackgroundRequested => {
                self.close_menu_immediately();

                if let Some(file) = self.state.get_active_file() {
                    let settings = self.state.get_settings();
                    let event_sender = self.event_sender.clone();
                    let state = self.state.clone();
                    let source_path = file.path.clone();

                    if !BgRemover::is_model_cached() {
                        let s = Strings::new(settings.general.language);
                        self.radial_ui.show_toast_with_duration(
                            s.downloading_model(),
                            false,
                            false,
                            self.last_click_pos.0,
                            self.last_click_pos.1,
                            3000,
                        );
                    }

                    thread::spawn(move || {
                        let start_time = Instant::now();
                        match BgRemover::remove_background(&source_path, &settings) {
                            Ok(output_path) => {
                                state.set_last_output_path(Some(output_path.clone()));
                                println!(
                                    "Arka plan silindi ({} ms): {}",
                                    start_time.elapsed().as_millis(),
                                    output_path.display()
                                );
                            }
                            Err(err) => {
                                eprintln!("Arka plan silme başarısız: {}", err);
                                let s = Strings::new(settings.general.language);
                                event_sender.send(AppEvent::ShowToast {
                                    message: s.err_bg_remove(&err),
                                    is_error: true,
                                });
                            }
                        }
                    });
                }
            }

            AppEvent::ResizeRequested { preset } => {
                self.close_menu_immediately();

                if let Some(file) = self.state.get_active_file() {
                    let settings = self.state.get_settings();
                    let event_sender = self.event_sender.clone();
                    let state = self.state.clone();
                    let source_path = file.path.clone();

                    thread::spawn(move || {
                        let start_time = Instant::now();
                        match ImageTools::resize(&source_path, preset, &settings) {
                            Ok(output_path) => {
                                state.set_last_output_path(Some(output_path.clone()));
                                println!(
                                    "Boyutlandırma tamamlandı ({} ms): {}",
                                    start_time.elapsed().as_millis(),
                                    output_path.display()
                                );
                            }
                            Err(err) => {
                                eprintln!("Boyutlandırma başarısız: {}", err);
                                let s = Strings::new(settings.general.language);
                                event_sender.send(AppEvent::ShowToast {
                                    message: s.err_resize(&err),
                                    is_error: true,
                                });
                            }
                        }
                    });
                }
            }

            AppEvent::CopyImageRequested => {
                self.close_menu_immediately();

                if let Some(file) = self.state.get_active_file() {
                    let lang = self.state.get_settings().general.language;
                    let event_sender = self.event_sender.clone();
                    let source_path = file.path.clone();

                    thread::spawn(move || {
                        let s = Strings::new(lang);
                        match clipboard::copy_image_to_clipboard(&source_path) {
                            Ok(()) => {
                                event_sender.send(AppEvent::ShowToast {
                                    message: s.copied_image().to_string(),
                                    is_error: false,
                                });
                            }
                            Err(err) => {
                                event_sender.send(AppEvent::ShowToast {
                                    message: s.err_clipboard(&err),
                                    is_error: true,
                                });
                            }
                        }
                    });
                }
            }

            AppEvent::CopyPathRequested => {
                self.close_menu_immediately();

                if let Some(file) = self.state.get_active_file() {
                    let s = Strings::new(self.state.get_settings().general.language);
                    let path_str = file.path.to_string_lossy().to_string();
                    match clipboard::copy_text_to_clipboard(&path_str) {
                        Ok(()) => {
                            self.radial_ui.show_toast_with_duration(
                                s.copied_path(),
                                false,
                                false,
                                self.last_click_pos.0,
                                self.last_click_pos.1,
                                1400,
                            );
                        }
                        Err(err) => {
                            self.radial_ui.show_toast(
                                &s.err_clipboard(&err),
                                true,
                                false,
                                self.last_click_pos.0,
                                self.last_click_pos.1,
                            );
                        }
                    }
                }
            }

            AppEvent::RotateCwRequested => {
                self.close_menu_immediately();

                if let Some(file) = self.state.get_active_file() {
                    let settings = self.state.get_settings();
                    let event_sender = self.event_sender.clone();
                    let state = self.state.clone();
                    let source_path = file.path.clone();

                    thread::spawn(move || {
                        match ImageTools::rotate_90_cw(&source_path, &settings) {
                            Ok(output_path) => {
                                state.set_last_output_path(Some(output_path.clone()));
                                println!("Görsel döndürüldü: {}", output_path.display());
                            }
                            Err(err) => {
                                let s = Strings::new(settings.general.language);
                                event_sender.send(AppEvent::ShowToast {
                                    message: s.err_rotate(&err),
                                    is_error: true,
                                });
                            }
                        }
                    });
                }
            }

            AppEvent::StripMetadataRequested => {
                self.close_menu_immediately();

                if let Some(file) = self.state.get_active_file() {
                    let settings = self.state.get_settings();
                    let event_sender = self.event_sender.clone();
                    let state = self.state.clone();
                    let source_path = file.path.clone();

                    thread::spawn(move || {
                        match ImageTools::strip_metadata(&source_path, &settings) {
                            Ok(output_path) => {
                                state.set_last_output_path(Some(output_path.clone()));
                                println!("Meta veriler temizlendi: {}", output_path.display());
                            }
                            Err(err) => {
                                let s = Strings::new(settings.general.language);
                                event_sender.send(AppEvent::ShowToast {
                                    message: s.err_strip_exif(&err),
                                    is_error: true,
                                });
                            }
                        }
                    });
                }
            }

            AppEvent::OpenFolder { path } => {
                NotificationManager::open_in_explorer(&path);
            }

            AppEvent::OpenLastOutputFolder => {
                if let Some(path) = self.state.get_last_output_path() {
                    NotificationManager::open_in_explorer(&path);
                } else if let Some(file) = self.state.get_active_file() {
                    NotificationManager::open_in_explorer(&file.path);
                }
            }

            AppEvent::CloseMenu => {
                self.close_menu_immediately();
            }

            AppEvent::ToggleEnabled => {
                let new_state = self.state.toggle_enabled();
                self.mouse_mgr.set_enabled(new_state);
                if let Some(ref tray) = self.tray {
                    tray.set_enabled(new_state);
                }
                let settings = self.state.get_settings();
                let _ = save_settings(&settings);
            }

            AppEvent::OpenSettings => {
                let current_settings = self.state.get_settings();
                self.settings_ui.show(&current_settings);
            }

            AppEvent::ShowAbout => {
                self.about_ui
                    .show(self.state.get_settings().general.language);
            }

            AppEvent::SettingsUpdated(new_settings) => {
                let _ = save_settings(&new_settings);
                let _ = set_startup(new_settings.general.start_with_windows);

                crate::i18n::set_current_language(new_settings.general.language);
                self.radial_ui.set_language(new_settings.general.language);
                self.mouse_mgr.set_enabled(new_settings.general.enabled);
                self.mouse_mgr
                    .set_middle_click_enabled(new_settings.shortcuts.middle_click_enabled);

                // Live re-register global shortcut if changed
                if self.keyboard_mgr.current_hotkey()
                    != new_settings.shortcuts.global_shortcut.trim()
                {
                    if let Err(err) = Self::spawn_hotkey_manager(
                        &mut self.keyboard_mgr,
                        &new_settings.shortcuts.global_shortcut,
                        &self.raw_sender,
                    ) {
                        let s = Strings::new(new_settings.general.language);
                        eprintln!("Kısayol güncellenemedi: {}", err);
                        self.radial_ui.show_toast(
                            &s.err_hotkey(&err),
                            true,
                            false,
                            self.last_click_pos.0,
                            self.last_click_pos.1,
                        );
                    }
                }

                // Dynamically sync system tray visibility, enabled state & language
                if new_settings.general.show_tray_icon {
                    if let Some(ref tray) = self.tray {
                        tray.set_enabled(new_settings.general.enabled);
                        tray.set_language(new_settings.general.language);
                    } else {
                        self.tray = Self::spawn_tray(
                            &self.raw_sender,
                            new_settings.general.enabled,
                            new_settings.general.language,
                        );
                    }
                } else {
                    self.tray = None;
                }

                self.state.update_settings(|s| *s = new_settings);
                println!("Ayarlar güncellendi ve kaydedildi.");
            }

            AppEvent::ShowToast { message, is_error } => {
                self.radial_ui.show_toast(
                    &message,
                    is_error,
                    false,
                    self.last_click_pos.0,
                    self.last_click_pos.1,
                );
            }

            AppEvent::ExitApp => {
                self.mouse_mgr.stop();
                self.keyboard_mgr.stop();
                self.tray = None;
                let _ = slint::quit_event_loop();
            }
        }
    }
}
