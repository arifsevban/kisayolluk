use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;

use crate::config::settings::Language;
use crate::conversion::ResizePreset;
use crate::core::event_manager::AppEvent;
use crate::files::file_context::FileContext;
use crate::files::file_type::SupportedImageFormat;
use crate::i18n::Strings;

slint::slint! {
    export struct TargetFormatItem {
        id: string,
        name: string,
        extension: string,
        pos_x: float,
        pos_y: float,
        size_w: float,
        size_h: float,
        path_data: string,
    }

    export struct PetalItem {
        id: string,
        title: string,
        subtitle: string,
        icon: string,
        arrow: string,
        has_submenu: bool,
        enabled: bool,
        pos_x: float,
        pos_y: float,
        size: float,
        path_data: string,
    }

    export component RadialMenuWindow inherits Window {
        title: "Kısayolluk";
        width: 440px;
        height: 440px;
        no-frame: true;
        background: transparent;
        always-on-top: true;

        in property <string> file_name: "resim.png";
        in property <string> file_format: "PNG";
        in property <string> file_size: "1.2 MB";

        // -1 = no submenu open, 0 = convert (top), 2 = resize (bottom), 3 = tools (left)
        in-out property <int> active_submenu: -1;
        in property <float> sat_center_deg: -90.0;
        in property <float> sat_span_deg: 156.0;

        in property <[PetalItem]> petals: [];
        in property <[TargetFormatItem]> target_formats: [];

        in property <string> toast_message: "";
        in property <bool> has_toast: false;
        in property <bool> toast_is_error: false;
        in property <bool> can_open_folder: false;
        in property <string> open_folder_label: "Klasörü Aç";

        callback petal_clicked(string);
        callback satellite_selected(string);
        callback close_requested();
        callback open_folder_clicked();

        pure function get_sector(mx: float, my: float, count: int) -> int {
            if (count <= 0) {
                return -1;
            }
            let dx = mx - 220.0;
            let dy = my - 220.0;
            let dist = Math.sqrt(dx * dx + dy * dy);
            if (dist < 56.0 || dist > 132.0) {
                return -1;
            }
            let a = Math.atan2(dy, dx) / 1deg;
            let sector_span = 360.0 / count;
            let shifted = a + 90.0 + (sector_span / 2.0);
            let positive_angle = shifted < 0.0 ? shifted + 360.0 : (shifted >= 360.0 ? shifted - 360.0 : shifted);
            return Math.floor(positive_angle / sector_span);
        }

        pure function get_sat_sector(mx: float, my: float, count: int) -> int {
            if (count <= 0 || root.active_submenu < 0) {
                return -1;
            }
            let dx = mx - 220.0;
            let dy = my - 220.0;
            let dist = Math.sqrt(dx * dx + dy * dy);
            if (dist <= 132.0 || dist > 208.0) {
                return -1;
            }
            let a = Math.atan2(dy, dx) / 1deg;
            let raw_diff = a - root.sat_center_deg;
            let diff = raw_diff > 180.0 ? raw_diff - 360.0 : (raw_diff < -180.0 ? raw_diff + 360.0 : raw_diff);
            let half_span = root.sat_span_deg / 2.0;
            if (diff < -half_span - 1.5 || diff > half_span + 1.5) {
                return -1;
            }
            let step = root.sat_span_deg / count;
            let offset = diff + half_span;
            let idx = Math.floor(offset / step);
            return idx < 0 ? 0 : (idx >= count ? count - 1 : idx);
        }

        forward-focus: key-handler;

        key-handler := FocusScope {
            key-pressed(event) => {
                if (event.text == Key.Escape) {
                    root.close_requested();
                    return accept;
                }
                return reject;
            }
        }

        // ============================================
        // 1. SOFT MINIMAL RADIAL MENU
        // ============================================
        if !root.has_toast: menu-box := Rectangle {
            width: 100%;
            height: 100%;

            property <int> hovered_sector: touch.has-hover ? root.get_sector(touch.mouse-x / 1px, touch.mouse-y / 1px, root.petals.length) : -1;
            property <int> hovered_sat: (root.active_submenu >= 0 && touch.has-hover) ? root.get_sat_sector(touch.mouse-x / 1px, touch.mouse-y / 1px, root.target_formats.length) : -1;

            // 1a. Primary Ring Soft Rounded Wedges
            for petal[index] in root.petals: Path {
                width: 440px;
                height: 440px;
                x: 0px;
                y: 0px;
                viewbox-x: 0;
                viewbox-y: 0;
                viewbox-width: 440;
                viewbox-height: 440;
                commands: petal.path_data;
                fill: (root.active_submenu == index)
                    ? rgba(194, 65, 75, 0.92)
                    : ((menu-box.hovered_sector == index && petal.enabled)
                        ? rgba(194, 65, 75, 0.88)
                        : (petal.enabled ? rgba(30, 31, 37, 0.91) : rgba(24, 25, 30, 0.72)));
                stroke: (root.active_submenu == index)
                    ? rgba(235, 130, 138, 0.70)
                    : ((menu-box.hovered_sector == index && petal.enabled)
                        ? rgba(235, 130, 138, 0.55)
                        : (petal.enabled ? rgba(255, 255, 255, 0.08) : rgba(255, 255, 255, 0.03)));
                stroke-width: ((menu-box.hovered_sector == index && petal.enabled) || (root.active_submenu == index)) ? 1.25px : 1.0px;
            }

            // 1b. Primary Ring Content: Crisp Vector Icon + Minimal Labels
            for petal[index] in root.petals: Rectangle {
                x: petal.pos_x * 1px;
                y: petal.pos_y * 1px;
                width: petal.size * 1px;
                height: petal.size * 1px;
                background: transparent;

                property <bool> is_active: (menu-box.hovered_sector == index && petal.enabled) || (root.active_submenu == index);

                VerticalLayout {
                    alignment: center;
                    spacing: 3px;

                    HorizontalLayout {
                        alignment: center;
                        Path {
                            width: 18px;
                            height: 18px;
                            viewbox-x: 0;
                            viewbox-y: 0;
                            viewbox-width: 24;
                            viewbox-height: 24;
                            commands: petal.icon;
                            fill: transparent;
                            stroke: is_active
                                ? rgb(252, 244, 245)
                                : (petal.enabled ? rgb(214, 216, 224) : rgb(100, 102, 112));
                            stroke-width: 1.7px;
                            stroke-line-cap: round;
                            stroke-line-join: round;
                        }
                    }

                    Text {
                        text: petal.title;
                        font-size: 10.5px;
                        font-weight: 600;
                        color: is_active
                            ? rgb(255, 248, 249)
                            : (petal.enabled ? rgb(236, 237, 241) : rgb(110, 112, 122));
                        horizontal-alignment: center;
                        overflow: elide;
                    }

                    if petal.subtitle != "": Text {
                        text: petal.subtitle;
                        font-size: 8px;
                        color: is_active
                            ? rgba(255, 228, 230, 0.85)
                            : (petal.enabled ? rgb(142, 145, 158) : rgb(82, 84, 94));
                        horizontal-alignment: center;
                        overflow: elide;
                    }

                    if petal.has_submenu: HorizontalLayout {
                        alignment: center;
                        Rectangle {
                            width: root.active_submenu == index ? 12px : 4px;
                            height: 3px;
                            border-radius: 1.5px;
                            background: is_active
                                ? rgba(255, 235, 237, 0.9)
                                : rgba(255, 255, 255, 0.24);
                        }
                    }
                }
            }

            // 1c. Center Minimal Frosted Hub (Neutral Typography)
            Rectangle {
                width: 112px;
                height: 112px;
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2;
                border-radius: 56px;
                background: rgba(24, 25, 30, 0.96);
                border-width: 1px;
                border-color: rgba(255, 255, 255, 0.08);

                VerticalLayout {
                    alignment: center;
                    spacing: 3px;
                    padding-left: 12px;
                    padding-right: 12px;

                    Text {
                        text: root.file_format;
                        font-size: 9px;
                        font-weight: 600;
                        letter-spacing: 0.8px;
                        color: rgb(156, 160, 174);
                        horizontal-alignment: center;
                    }

                    Text {
                        text: root.file_name;
                        font-size: 10px;
                        font-weight: 500;
                        color: rgb(232, 233, 238);
                        horizontal-alignment: center;
                        overflow: elide;
                    }

                    Text {
                        text: root.file_size;
                        font-size: 8.5px;
                        color: rgb(120, 124, 138);
                        horizontal-alignment: center;
                    }
                }
            }

            // ============================================
            // 1d. DYNAMIC OUTER SATELLITE ARC TIER
            // ============================================
            if root.active_submenu >= 0: Rectangle {
                width: 100%;
                height: 100%;

                for item[index] in root.target_formats: Path {
                    width: 440px;
                    height: 440px;
                    x: 0px;
                    y: 0px;
                    viewbox-x: 0;
                    viewbox-y: 0;
                    viewbox-width: 440;
                    viewbox-height: 440;
                    commands: item.path_data;
                    fill: (menu-box.hovered_sat == index)
                        ? rgba(194, 65, 75, 0.94)
                        : rgba(34, 35, 42, 0.94);
                    stroke: (menu-box.hovered_sat == index)
                        ? rgba(235, 130, 138, 0.72)
                        : rgba(255, 255, 255, 0.10);
                    stroke-width: (menu-box.hovered_sat == index) ? 1.25px : 1.0px;
                }

                for item[index] in root.target_formats: Rectangle {
                    x: item.pos_x * 1px;
                    y: item.pos_y * 1px;
                    width: item.size_w * 1px;
                    height: item.size_h * 1px;
                    background: transparent;

                    VerticalLayout {
                        alignment: center;
                        spacing: 1px;

                        Text {
                            text: item.name;
                            font-size: 10.5px;
                            font-weight: 600;
                            color: (menu-box.hovered_sat == index) ? rgb(255, 248, 249) : rgb(236, 237, 242);
                            horizontal-alignment: center;
                            overflow: elide;
                        }
                        if item.extension != "": Text {
                            text: item.extension;
                            font-size: 7.5px;
                            color: (menu-box.hovered_sat == index)
                                ? rgba(255, 228, 230, 0.85)
                                : rgb(142, 145, 158);
                            horizontal-alignment: center;
                            overflow: elide;
                        }
                    }
                }
            }

            // 1e. Master Interactive Touch Area
            touch := TouchArea {
                width: 100%;
                height: 100%;
                mouse-cursor: (((menu-box.hovered_sector >= 0 && menu-box.hovered_sector < root.petals.length && root.petals[menu-box.hovered_sector].enabled)) || (menu-box.hovered_sat >= 0)) ? pointer : default;

                clicked => {
                    let dx = (touch.mouse-x - 220px) / 1px;
                    let dy = (touch.mouse-y - 220px) / 1px;
                    let dist = Math.sqrt(dx * dx + dy * dy);

                    // Satellite arc click
                    if (root.active_submenu >= 0 && dist > 132.0 && dist <= 208.0) {
                        let sat = root.get_sat_sector(touch.mouse-x / 1px, touch.mouse-y / 1px, root.target_formats.length);
                        if (sat >= 0 && sat < root.target_formats.length) {
                            root.satellite_selected(root.target_formats[sat].id);
                            return;
                        }
                    }

                    // Primary ring click
                    if (dist >= 56.0 && dist <= 132.0) {
                        let s = root.get_sector(touch.mouse-x / 1px, touch.mouse-y / 1px, root.petals.length);
                        if (s >= 0 && s < root.petals.length) {
                            if (root.petals[s].enabled) {
                                root.petal_clicked(root.petals[s].id);
                                return;
                            }
                        }
                    }

                    // Clicked outside or center -> close
                    root.close_requested();
                }
            }
        }

        // ============================================
        // 2. SOFT MINIMAL TOAST PILL OVERLAY
        // ============================================
        if root.has_toast: Rectangle {
            width: 100%;
            height: 100%;
            background: transparent;

            // Clicking outside the pill closes it
            TouchArea {
                clicked => { root.close_requested(); }
            }

            Rectangle {
                width: 288px;
                height: root.can_open_folder ? 112px : 74px;
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2;
                border-radius: 18px;
                background: rgba(24, 25, 30, 0.95);
                border-width: 1px;
                border-color: root.toast_is_error
                    ? rgba(224, 108, 117, 0.35)
                    : rgba(255, 255, 255, 0.10);
                drop-shadow-blur: 20px;
                drop-shadow-color: rgba(0, 0, 0, 0.60);

                // Block click-through on card surface
                TouchArea { }

                VerticalLayout {
                    padding-left: 16px;
                    padding-right: 14px;
                    padding-top: 12px;
                    padding-bottom: 12px;
                    spacing: 10px;
                    alignment: center;

                    HorizontalLayout {
                        spacing: 12px;
                        alignment: space-between;

                        HorizontalLayout {
                            spacing: 10px;
                            alignment: start;

                            // Soft status dot
                            VerticalLayout {
                                alignment: center;
                                Rectangle {
                                    width: 9px;
                                    height: 9px;
                                    border-radius: 4.5px;
                                    background: root.toast_is_error
                                        ? rgb(232, 112, 120)
                                        : rgb(110, 207, 152);
                                }
                            }

                            Text {
                                text: root.toast_message;
                                font-size: 11.5px;
                                font-weight: 500;
                                color: rgb(236, 237, 242);
                                vertical-alignment: center;
                                wrap: word-wrap;
                                max-width: 212px;
                            }
                        }

                        // Subtle close button
                        VerticalLayout {
                            alignment: center;
                            close-touch := TouchArea {
                                width: 24px;
                                height: 24px;
                                mouse-cursor: pointer;
                                clicked => { root.close_requested(); }

                                Rectangle {
                                    border-radius: 12px;
                                    background: close-touch.has-hover
                                        ? rgba(255, 255, 255, 0.10)
                                        : transparent;

                                    Text {
                                        text: "×";
                                        font-size: 15px;
                                        color: rgb(156, 160, 174);
                                        horizontal-alignment: center;
                                        vertical-alignment: center;
                                    }
                                }
                            }
                        }
                    }

                    if root.can_open_folder: HorizontalLayout {
                        alignment: end;
                        open-touch := TouchArea {
                            width: 108px;
                            height: 28px;
                            mouse-cursor: pointer;
                            clicked => { root.open_folder_clicked(); }

                            Rectangle {
                                border-radius: 14px;
                                background: open-touch.has-hover
                                    ? rgba(194, 65, 75, 0.92)
                                    : rgba(255, 255, 255, 0.08);
                                border-width: 1px;
                                border-color: open-touch.has-hover
                                    ? rgba(235, 130, 138, 0.55)
                                    : rgba(255, 255, 255, 0.10);

                                Text {
                                    text: root.open_folder_label;
                                    font-size: 10.5px;
                                    font-weight: 600;
                                    color: rgb(242, 243, 246);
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
}

// Clean 24x24 Lucide-style monochrome SVG vector icons
const ICON_CONVERT: &str =
    "M 7 9 L 17 9 M 14 6 L 17 9 L 14 12 M 17 15 L 7 15 M 10 12 L 7 15 L 10 18";
const ICON_REMOVE_BG: &str =
    "M 12 3 L 13.8 8.6 L 19.5 10.4 L 13.8 12.2 L 12 17.8 L 10.2 12.2 L 4.5 10.4 L 10.2 8.6 Z M 18 16 L 18.8 18.2 L 21 19 L 18.8 19.8 L 18 22 L 17.2 19.8 L 15 19 L 17.2 18.2 Z";
const ICON_RESIZE: &str =
    "M 15 4 L 20 4 L 20 9 M 9 20 L 4 20 L 4 15 M 20 4 L 13.5 10.5 M 4 20 L 10.5 13.5";
const ICON_TOOLS: &str =
    "M 5 7 L 19 7 M 5 12 L 19 12 M 5 17 L 19 17 M 9 5 L 9 9 M 15 10 L 15 14 M 11 15 L 11 19";

#[derive(Debug, Clone)]
pub struct PetalDefinition {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub icon: String,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct SatelliteEntry {
    pub id: String,
    pub label: String,
    pub sublabel: String,
}

/// Generates an SVG path for an annular sector (curved ring wedge) with soft rounded corners.
pub fn generate_annular_wedge_path(
    cx: f32,
    cy: f32,
    r_in: f32,
    r_out: f32,
    angle_start_rad: f32,
    angle_end_rad: f32,
    corner_radius: f32,
) -> String {
    let r_c = corner_radius.min((r_out - r_in) * 0.25);
    let delta_out = r_c / r_out;
    let delta_in = r_c / r_in;

    let (sin_s, cos_s) = angle_start_rad.sin_cos();
    let (sin_e, cos_e) = angle_end_rad.sin_cos();

    let v1x = cx + r_out * cos_s;
    let v1y = cy + r_out * sin_s;

    let v2x = cx + r_out * cos_e;
    let v2y = cy + r_out * sin_e;

    let v3x = cx + r_in * cos_e;
    let v3y = cy + r_in * sin_e;

    let v4x = cx + r_in * cos_s;
    let v4y = cy + r_in * sin_s;

    let e1x = cx + (r_out - r_c) * cos_s;
    let e1y = cy + (r_out - r_c) * sin_s;

    let e2x = cx + (r_out - r_c) * cos_e;
    let e2y = cy + (r_out - r_c) * sin_e;

    let e3x = cx + (r_in + r_c) * cos_e;
    let e3y = cy + (r_in + r_c) * sin_e;

    let e4x = cx + (r_in + r_c) * cos_s;
    let e4y = cy + (r_in + r_c) * sin_s;

    let (sin_s_out, cos_s_out) = (angle_start_rad + delta_out).sin_cos();
    let a1x = cx + r_out * cos_s_out;
    let a1y = cy + r_out * sin_s_out;

    let (sin_e_out, cos_e_out) = (angle_end_rad - delta_out).sin_cos();
    let a2x = cx + r_out * cos_e_out;
    let a2y = cy + r_out * sin_e_out;

    let (sin_e_in, cos_e_in) = (angle_end_rad - delta_in).sin_cos();
    let a3x = cx + r_in * cos_e_in;
    let a3y = cy + r_in * sin_e_in;

    let (sin_s_in, cos_s_in) = (angle_start_rad + delta_in).sin_cos();
    let a4x = cx + r_in * cos_s_in;
    let a4y = cy + r_in * sin_s_in;

    format!(
        "M {:.1} {:.1} L {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} A {:.1} {:.1} 0 0 1 {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} L {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} A {:.1} {:.1} 0 0 0 {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} Z",
        e4x, e4y,
        e1x, e1y,
        v1x, v1y, a1x, a1y,
        r_out, r_out, a2x, a2y,
        v2x, v2y, e2x, e2y,
        e3x, e3y,
        v3x, v3y, a3x, a3y,
        r_in, r_in, a4x, a4y,
        v4x, v4y, e4x, e4y,
    )
}

/// Dynamically calculates soft annular wedge sectors and coordinates for any number of petals N.
pub fn create_daisy_petals(
    definitions: &[PetalDefinition],
    center_x: f32,
    center_y: f32,
) -> Vec<PetalItem> {
    let count = definitions.len().max(3);
    let n = count as f32;

    let step = 2.0 * std::f32::consts::PI / n;
    let gap = 0.0_f32;

    let r_in = 56.0_f32;
    let r_out = 132.0_f32;
    let r_mid = (r_in + r_out) / 2.0; // 94.0
    let content_size = 64.0_f32;

    definitions
        .iter()
        .enumerate()
        .map(|(i, def)| {
            let mid_angle = -std::f32::consts::FRAC_PI_2 + (i as f32) * step;
            let start_angle = mid_angle - (step - gap) / 2.0;
            let end_angle = mid_angle + (step - gap) / 2.0;

            let path_data = generate_annular_wedge_path(
                center_x,
                center_y,
                r_in,
                r_out,
                start_angle,
                end_angle,
                0.0,
            );

            let label_cx = center_x + r_mid * mid_angle.cos();
            let label_cy = center_y + r_mid * mid_angle.sin();
            let px = (label_cx - content_size / 2.0).round();
            let py = (label_cy - content_size / 2.0).round();

            let deg = mid_angle.to_degrees().rem_euclid(360.0);
            let arrow = if (deg >= 225.0 && deg < 315.0) || deg == 270.0 {
                "▲"
            } else if deg >= 315.0 || deg < 45.0 {
                "▶"
            } else if deg >= 45.0 && deg < 135.0 {
                "▼"
            } else {
                "◀"
            };

            let has_submenu = matches!(def.id.as_str(), "convert" | "resize" | "tools");

            PetalItem {
                id: def.id.clone().into(),
                title: def.title.clone().into(),
                subtitle: def.subtitle.clone().into(),
                icon: def.icon.clone().into(),
                arrow: arrow.into(),
                has_submenu,
                enabled: def.enabled,
                pos_x: px,
                pos_y: py,
                size: content_size,
                path_data: path_data.into(),
            }
        })
        .collect()
}

/// Builds satellite arc slices for any generic list of sub-items centered at `parent_mid_angle`.
pub fn create_satellite_items(
    entries: &[SatelliteEntry],
    cx: f32,
    cy: f32,
    parent_mid_angle: f32,
    span_deg: f32,
) -> Vec<TargetFormatItem> {
    let count = entries.len().max(1);
    let k = count as f32;

    let total_span = span_deg.to_radians();
    let step = total_span / k;
    let gap = 0.0_f32;

    let r_in = 132.0_f32;
    let r_out = 204.0_f32;
    let r_mid = (r_in + r_out) / 2.0; // 168.0
    let box_w = 56.0_f32;
    let box_h = 38.0_f32;
    let corner_radius = 0.0_f32;

    let start_base = parent_mid_angle - total_span / 2.0;

    entries
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let mid_angle = start_base + (i as f32 + 0.5) * step;
            let start_angle = mid_angle - (step - gap) / 2.0;
            let end_angle = mid_angle + (step - gap) / 2.0;

            let path_data = generate_annular_wedge_path(
                cx,
                cy,
                r_in,
                r_out,
                start_angle,
                end_angle,
                corner_radius,
            );

            let label_cx = cx + r_mid * mid_angle.cos();
            let label_cy = cy + r_mid * mid_angle.sin();
            let px = (label_cx - box_w / 2.0).round();
            let py = (label_cy - box_h / 2.0).round();

            TargetFormatItem {
                id: item.id.clone().into(),
                name: item.label.clone().into(),
                extension: item.sublabel.clone().into(),
                pos_x: px,
                pos_y: py,
                size_w: box_w,
                size_h: box_h,
                path_data: path_data.into(),
            }
        })
        .collect()
}

/// Dynamically calculates satellite arc pie slices for target image formats.
pub fn create_satellite_petals(
    formats: &[SupportedImageFormat],
    cx: f32,
    cy: f32,
    parent_mid_angle: f32,
) -> Vec<TargetFormatItem> {
    let entries: Vec<SatelliteEntry> = formats
        .iter()
        .map(|f| SatelliteEntry {
            id: format!("fmt:{}", f.default_extension()),
            label: f.display_name().to_string(),
            sublabel: format!(".{}", f.default_extension()),
        })
        .collect();

    let span_deg = (entries.len() as f32 * 26.0).clamp(108.0, 162.0);
    create_satellite_items(&entries, cx, cy, parent_mid_angle, span_deg)
}

fn build_resize_satellites(lang: Language) -> (Vec<TargetFormatItem>, f32) {
    let s = Strings::new(lang);
    // Reverse order so the bottom arc reads naturally left-to-right (75% -> 720p)
    let entries: Vec<SatelliteEntry> = ResizePreset::all()
        .iter()
        .rev()
        .map(|p| SatelliteEntry {
            id: format!("resize:{}", p.id()),
            label: match (p, lang) {
                (ResizePreset::Percent75, Language::En) => "75%".to_string(),
                (ResizePreset::Percent50, Language::En) => "50%".to_string(),
                (ResizePreset::Percent25, Language::En) => "25%".to_string(),
                _ => p.label().to_string(),
            },
            sublabel: match p {
                ResizePreset::Percent75 | ResizePreset::Percent50 | ResizePreset::Percent25 => {
                    s.resize_scale_sub().to_string()
                }
                ResizePreset::Fit1080p => "HD".to_string(),
                ResizePreset::Fit720p => "web".to_string(),
            },
        })
        .collect();

    let span_deg = 132.0;
    let items = create_satellite_items(
        &entries,
        220.0,
        220.0,
        std::f32::consts::FRAC_PI_2,
        span_deg,
    );
    (items, span_deg)
}

fn build_tools_satellites(lang: Language) -> (Vec<TargetFormatItem>, f32) {
    let s = Strings::new(lang);
    // Reversed so the left arc reads naturally top-to-bottom
    let entries = vec![
        SatelliteEntry {
            id: "tool:strip_exif".to_string(),
            label: s.tool_strip_exif().to_string(),
            sublabel: s.tool_strip_exif_sub().to_string(),
        },
        SatelliteEntry {
            id: "tool:rotate_cw".to_string(),
            label: "90° ↻".to_string(),
            sublabel: s.tool_rotate_sub().to_string(),
        },
        SatelliteEntry {
            id: "tool:copy_path".to_string(),
            label: s.tool_copy_path().to_string(),
            sublabel: s.tool_copy_path_sub().to_string(),
        },
        SatelliteEntry {
            id: "tool:copy_image".to_string(),
            label: s.tool_copy_image().to_string(),
            sublabel: s.tool_copy_image_sub().to_string(),
        },
    ];

    let span_deg = 118.0;
    let items = create_satellite_items(&entries, 220.0, 220.0, std::f32::consts::PI, span_deg);
    (items, span_deg)
}

pub struct RadialMenuController {
    window: RadialMenuWindow,
    current_format: Rc<RefCell<Option<SupportedImageFormat>>>,
    current_language: Rc<RefCell<Language>>,
}

impl RadialMenuController {
    pub fn new(event_sender: Sender<AppEvent>) -> Result<Self, slint::PlatformError> {
        let window = RadialMenuWindow::new()?;
        let current_format: Rc<RefCell<Option<SupportedImageFormat>>> = Rc::new(RefCell::new(None));
        let current_language: Rc<RefCell<Language>> = Rc::new(RefCell::new(Language::Tr));

        let sender_clone = event_sender.clone();
        let win_weak_close = window.as_weak();
        window.on_close_requested(move || {
            crate::platform::windows::mouse_hook::set_menu_closed();
            if let Some(win) = win_weak_close.upgrade() {
                let _ = win.hide();
            }
            let _ = sender_clone.send(AppEvent::CloseMenu);
        });

        let sender_clone_petal = event_sender.clone();
        let win_weak_petal = window.as_weak();
        let fmt_ref = current_format.clone();
        let lang_ref = current_language.clone();
        window.on_petal_clicked(move |petal_id| {
            let Some(win) = win_weak_petal.upgrade() else {
                return;
            };
            let lang = *lang_ref.borrow();

            match petal_id.as_str() {
                "convert" => {
                    if win.get_active_submenu() == 0 {
                        win.set_active_submenu(-1);
                    } else {
                        let targets = SupportedImageFormat::targets_for(*fmt_ref.borrow());
                        let span_deg = (targets.len() as f32 * 26.0).clamp(108.0, 162.0);
                        let sat_items = create_satellite_petals(
                            &targets,
                            220.0,
                            220.0,
                            -std::f32::consts::FRAC_PI_2,
                        );
                        win.set_target_formats(ModelRc::from(Rc::new(VecModel::from(sat_items))));
                        win.set_sat_center_deg(-90.0);
                        win.set_sat_span_deg(span_deg);
                        win.set_active_submenu(0);
                    }
                }
                "remove_bg" => {
                    crate::platform::windows::mouse_hook::set_menu_closed();
                    let _ = win.hide();
                    let _ = sender_clone_petal.send(AppEvent::RemoveBackgroundRequested);
                }
                "resize" => {
                    if win.get_active_submenu() == 2 {
                        win.set_active_submenu(-1);
                    } else {
                        let (sat_items, span_deg) = build_resize_satellites(lang);
                        win.set_target_formats(ModelRc::from(Rc::new(VecModel::from(sat_items))));
                        win.set_sat_center_deg(90.0);
                        win.set_sat_span_deg(span_deg);
                        win.set_active_submenu(2);
                    }
                }
                "tools" => {
                    if win.get_active_submenu() == 3 {
                        win.set_active_submenu(-1);
                    } else {
                        let (sat_items, span_deg) = build_tools_satellites(lang);
                        win.set_target_formats(ModelRc::from(Rc::new(VecModel::from(sat_items))));
                        win.set_sat_center_deg(180.0);
                        win.set_sat_span_deg(span_deg);
                        win.set_active_submenu(3);
                    }
                }
                _ => {}
            }
        });

        let sender_clone = event_sender.clone();
        let win_weak_sat = window.as_weak();
        window.on_satellite_selected(move |action_id| {
            crate::platform::windows::mouse_hook::set_menu_closed();
            if let Some(win) = win_weak_sat.upgrade() {
                win.set_active_submenu(-1);
                let _ = win.hide();
            }

            let id = action_id.as_str();
            if let Some(ext) = id.strip_prefix("fmt:") {
                if let Some(fmt) = SupportedImageFormat::from_extension(ext) {
                    let _ = sender_clone.send(AppEvent::ConvertRequested { target_format: fmt });
                }
            } else if let Some(preset_id) = id.strip_prefix("resize:") {
                if let Some(preset) = ResizePreset::from_id(preset_id) {
                    let _ = sender_clone.send(AppEvent::ResizeRequested { preset });
                }
            } else {
                match id {
                    "tool:copy_image" => {
                        let _ = sender_clone.send(AppEvent::CopyImageRequested);
                    }
                    "tool:copy_path" => {
                        let _ = sender_clone.send(AppEvent::CopyPathRequested);
                    }
                    "tool:rotate_cw" => {
                        let _ = sender_clone.send(AppEvent::RotateCwRequested);
                    }
                    "tool:strip_exif" => {
                        let _ = sender_clone.send(AppEvent::StripMetadataRequested);
                    }
                    _ => {}
                }
            }
        });

        let sender_clone = event_sender.clone();
        let win_weak_folder = window.as_weak();
        window.on_open_folder_clicked(move || {
            crate::platform::windows::mouse_hook::set_menu_closed();
            if let Some(win) = win_weak_folder.upgrade() {
                let _ = win.hide();
            }
            let _ = sender_clone.send(AppEvent::OpenLastOutputFolder);
        });

        Ok(Self {
            window,
            current_format,
            current_language,
        })
    }

    pub fn set_language(&self, lang: Language) {
        *self.current_language.borrow_mut() = lang;
        let s = Strings::new(lang);
        self.window.set_open_folder_label(s.open_folder().into());
    }

    fn position_window_clamped(&self, x: i32, y: i32) {
        let scale = self.window.window().scale_factor().max(0.5);
        let full = (440.0 * scale).round() as i32;
        let half = full / 2;

        let (pos_x, pos_y) = if let Some((left, top, right, bottom)) =
            crate::platform::windows::mouse_hook::get_monitor_work_area(x, y)
        {
            let max_x = (right - full).max(left);
            let max_y = (bottom - full).max(top);
            ((x - half).clamp(left, max_x), (y - half).clamp(top, max_y))
        } else {
            ((x - half).max(0), (y - half).max(0))
        };

        self.window
            .window()
            .set_position(slint::PhysicalPosition::new(pos_x, pos_y));
        crate::platform::windows::mouse_hook::set_menu_bounds_scaled(true, pos_x, pos_y, scale);
    }

    pub fn show_menu(&self, file: &FileContext, x: i32, y: i32) {
        *self.current_format.borrow_mut() = file.format;

        self.window.set_file_name(file.file_name.clone().into());
        let fmt_display = file
            .format
            .map(|f| f.display_name())
            .unwrap_or_else(|| &file.extension)
            .to_uppercase();
        self.window.set_file_format(fmt_display.into());

        let size_kb = file.size_bytes as f64 / 1024.0;
        let size_str = if size_kb >= 1024.0 {
            format!("{:.1} MB", size_kb / 1024.0)
        } else {
            format!("{:.0} KB", size_kb.max(1.0))
        };
        self.window.set_file_size(size_str.into());

        let s = Strings::new(*self.current_language.borrow());
        let petals_def = vec![
            PetalDefinition {
                id: "convert".to_string(),
                title: s.petal_convert_title().to_string(),
                subtitle: s.petal_convert_sub().to_string(),
                icon: ICON_CONVERT.to_string(),
                enabled: true,
            },
            PetalDefinition {
                id: "remove_bg".to_string(),
                title: s.petal_bg_title().to_string(),
                subtitle: s.petal_bg_sub().to_string(),
                icon: ICON_REMOVE_BG.to_string(),
                enabled: true,
            },
            PetalDefinition {
                id: "resize".to_string(),
                title: s.petal_resize_title().to_string(),
                subtitle: s.petal_resize_sub().to_string(),
                icon: ICON_RESIZE.to_string(),
                enabled: true,
            },
            PetalDefinition {
                id: "tools".to_string(),
                title: s.petal_tools_title().to_string(),
                subtitle: s.petal_tools_sub().to_string(),
                icon: ICON_TOOLS.to_string(),
                enabled: true,
            },
        ];

        let petals = create_daisy_petals(&petals_def, 220.0, 220.0);
        self.window
            .set_petals(ModelRc::from(Rc::new(VecModel::from(petals))));

        // Pre-populate conversion satellites for quick opening
        let targets = SupportedImageFormat::targets_for(file.format);
        let span_deg = (targets.len() as f32 * 26.0).clamp(108.0, 162.0);
        let sat_items =
            create_satellite_petals(&targets, 220.0, 220.0, -std::f32::consts::FRAC_PI_2);
        self.window
            .set_target_formats(ModelRc::from(Rc::new(VecModel::from(sat_items))));
        self.window.set_sat_center_deg(-90.0);
        self.window.set_sat_span_deg(span_deg);

        self.window.set_active_submenu(-1);
        self.window.set_has_toast(false);

        self.position_window_clamped(x, y);
        let _ = self.window.show();
    }

    pub fn show_toast(&self, message: &str, is_error: bool, can_open_folder: bool, x: i32, y: i32) {
        self.show_toast_with_duration(
            message,
            is_error,
            can_open_folder,
            x,
            y,
            if is_error { 3200 } else { 1800 },
        );
    }

    pub fn show_toast_with_duration(
        &self,
        message: &str,
        is_error: bool,
        can_open_folder: bool,
        x: i32,
        y: i32,
        duration_ms: u64,
    ) {
        self.window.set_toast_message(message.into());
        self.window.set_toast_is_error(is_error);
        self.window.set_can_open_folder(can_open_folder);
        self.window.set_active_submenu(-1);
        self.window.set_has_toast(true);

        self.position_window_clamped(x, y);
        let _ = self.window.show();

        let win_weak = self.window.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(duration_ms), move || {
            if let Some(win) = win_weak.upgrade() {
                if win.get_has_toast() {
                    crate::platform::windows::mouse_hook::set_menu_closed();
                    let _ = win.hide();
                }
            }
        });
    }

    pub fn hide(&self) {
        self.window.set_active_submenu(-1);
        crate::platform::windows::mouse_hook::set_menu_closed();
        let _ = self.window.hide();
    }
}
