use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Mutex;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n::tr_current;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseEvent {
    MiddleClick { x: i32, y: i32 },
    OutsideClick,
}

static HOOK_ENABLED: AtomicBool = AtomicBool::new(true);
static MIDDLE_CLICK_ENABLED: AtomicBool = AtomicBool::new(true);
static WAS_MBUTTON_DOWN: AtomicBool = AtomicBool::new(false);
static MBUTTON_DOWN_POS_X: AtomicI32 = AtomicI32::new(0);
static MBUTTON_DOWN_POS_Y: AtomicI32 = AtomicI32::new(0);
static LAST_HOOK_DURATION_NS: AtomicU64 = AtomicU64::new(0);

static MENU_OPEN: AtomicBool = AtomicBool::new(false);
static MENU_POS_X: AtomicI32 = AtomicI32::new(0);
static MENU_POS_Y: AtomicI32 = AtomicI32::new(0);
static MENU_HALF_SIZE: AtomicI32 = AtomicI32::new(220);
static MENU_RADIUS: AtomicI32 = AtomicI32::new(225);

static EVENT_SENDER: Mutex<Option<Sender<MouseEvent>>> = Mutex::new(None);
static HOOK_HANDLE: AtomicIsize = AtomicIsize::new(0);

fn send_mouse_event(event: MouseEvent) {
    if let Ok(guard) = EVENT_SENDER.try_lock() {
        if let Some(ref sender) = *guard {
            let _ = sender.send(event);
        }
    }
}

pub struct MouseHookHandle {
    thread_handle: Option<JoinHandle<()>>,
    thread_id: u32,
}

impl MouseHookHandle {
    pub fn set_enabled(&self, enabled: bool) {
        HOOK_ENABLED.store(enabled, Ordering::SeqCst);
    }

    pub fn set_middle_click_enabled(&self, enabled: bool) {
        MIDDLE_CLICK_ENABLED.store(enabled, Ordering::SeqCst);
    }

    /// Kept for API compatibility.
    pub fn set_double_click_time_ms(&self, _ms: u64) {}

    pub fn stop(mut self) {
        if self.thread_id != 0 {
            unsafe {
                let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(handle) = self.thread_handle.take() {
            let _ = handle.join();
        }
    }
}

/// Returns `(left, top, right, bottom)` work area of the monitor containing `(x, y)`.
pub fn get_monitor_work_area(x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if hmon.0.is_null() {
            return None;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut info).as_bool() {
            let r = info.rcWork;
            Some((r.left, r.top, r.right, r.bottom))
        } else {
            None
        }
    }
}

/// Returns current physical cursor coordinates `(x, y)`.
pub fn get_cursor_position() -> (i32, i32) {
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_ok() {
            (pt.x, pt.y)
        } else {
            (400, 300)
        }
    }
}

pub fn get_last_hook_duration_ns() -> u64 {
    LAST_HOOK_DURATION_NS.load(Ordering::Relaxed)
}

pub fn set_menu_bounds(open: bool, pos_x: i32, pos_y: i32) {
    set_menu_bounds_scaled(open, pos_x, pos_y, 1.0);
}

pub fn set_menu_bounds_scaled(open: bool, pos_x: i32, pos_y: i32, scale: f32) {
    let half = (220.0 * scale).round() as i32;
    let radius = (225.0 * scale).round() as i32;
    MENU_POS_X.store(pos_x, Ordering::Relaxed);
    MENU_POS_Y.store(pos_y, Ordering::Relaxed);
    MENU_HALF_SIZE.store(half, Ordering::Relaxed);
    MENU_RADIUS.store(radius, Ordering::Relaxed);
    MENU_OPEN.store(open, Ordering::Relaxed);
}

pub fn set_menu_closed() {
    MENU_OPEN.store(false, Ordering::Relaxed);
}

pub fn start_mouse_hook(
    sender: Sender<MouseEvent>,
) -> std::result::Result<MouseHookHandle, String> {
    if let Ok(mut guard) = EVENT_SENDER.lock() {
        *guard = Some(sender);
    }

    let (ready_tx, ready_rx) = std::sync::mpsc::channel();

    let thread_handle = thread::spawn(move || unsafe {
        let thread_id = GetCurrentThreadId();

        // 1. Ensure message queue exists for this thread before registering hook
        let mut msg = MSG::default();
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);

        // 2. Obtain current module handle for global hook registration
        let hinstance = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
        let hinstance_cast = HINSTANCE(hinstance.0);

        let hook = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(low_level_mouse_proc),
            Some(hinstance_cast),
            0,
        );

        match hook {
            Ok(h) => {
                HOOK_HANDLE.store(h.0 as isize, Ordering::SeqCst);
                let _ = ready_tx.send(Ok(thread_id));
            }
            Err(e) => {
                let _ = ready_tx.send(Err(format!(
                    "{}: {}",
                    tr_current("Mouse hook başlatılamadı", "Failed to start mouse hook"),
                    e
                )));
                return;
            }
        }

        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let raw = HOOK_HANDLE.swap(0, Ordering::SeqCst);
        if raw != 0 {
            let _ = UnhookWindowsHookEx(HHOOK(raw as *mut std::ffi::c_void));
        }
    });

    match ready_rx.recv_timeout(Duration::from_secs(3)) {
        Ok(Ok(thread_id)) => Ok(MouseHookHandle {
            thread_handle: Some(thread_handle),
            thread_id,
        }),
        Ok(Err(e)) => Err(e),
        Err(_) => Err(tr_current(
            "Mouse hook başlatma zaman aşımına uğradı.",
            "Mouse hook startup timed out.",
        )
        .to_string()),
    }
}

#[inline]
pub fn matches_wide_ignore_ascii_case(slice: &[u16], target: PCWSTR) -> bool {
    unsafe {
        let mut ptr = target.0;
        let mut i = 0;
        while *ptr != 0 {
            if i >= slice.len() {
                return false;
            }
            let c1 = slice[i];
            let c2 = *ptr;
            if c1 != c2 {
                let lower1 = if c1 <= 0x7F {
                    (c1 as u8).to_ascii_lowercase() as u16
                } else {
                    c1
                };
                let lower2 = if c2 <= 0x7F {
                    (c2 as u8).to_ascii_lowercase() as u16
                } else {
                    c2
                };
                if lower1 != lower2 {
                    return false;
                }
            }
            ptr = ptr.add(1);
            i += 1;
        }
        i == slice.len()
    }
}

#[inline]
unsafe fn is_shift_pressed() -> bool {
    (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0
}

/// Returns true if `pt` targets the Desktop or (with Shift held) File Explorer.
///
/// # Safety
/// Calls Win32 window-query APIs that require a valid screen-space `POINT`.
#[inline]
pub unsafe fn is_desktop_or_explorer_point(pt: POINT) -> bool {
    let hwnd = WindowFromPoint(pt);
    if hwnd.0.is_null() {
        return false;
    }

    let mut buf = [0u16; 64];
    let len = GetClassNameW(hwnd, &mut buf);
    if len > 0 {
        let name = &buf[..len as usize];
        // Exclude Windows Taskbar explicitly so taskbar middle-clicks are never intercepted
        if matches_wide_ignore_ascii_case(name, w!("Shell_TrayWnd"))
            || matches_wide_ignore_ascii_case(name, w!("Shell_SecondaryTrayWnd"))
        {
            return false;
        }
        // Immediate desktop window classes under cursor (plain middle-click allowed)
        if matches_wide_ignore_ascii_case(name, w!("Progman"))
            || matches_wide_ignore_ascii_case(name, w!("WorkerW"))
        {
            return true;
        }
    }

    let root = GetAncestor(hwnd, GA_ROOT);
    let target = if root.0.is_null() { hwnd } else { root };

    let len_root = GetClassNameW(target, &mut buf);
    if len_root > 0 {
        let root_name = &buf[..len_root as usize];
        if matches_wide_ignore_ascii_case(root_name, w!("Shell_TrayWnd"))
            || matches_wide_ignore_ascii_case(root_name, w!("Shell_SecondaryTrayWnd"))
        {
            return false;
        }
        if matches_wide_ignore_ascii_case(root_name, w!("Progman"))
            || matches_wide_ignore_ascii_case(root_name, w!("WorkerW"))
        {
            return true;
        }
        // In File Explorer, require Shift+MiddleClick so Windows 11 native
        // "open folder in new tab" and "close tab" middle-clicks remain intact.
        if matches_wide_ignore_ascii_case(root_name, w!("CabinetWClass"))
            || matches_wide_ignore_ascii_case(root_name, w!("ExploreWClass"))
        {
            return is_shift_pressed();
        }
    }

    false
}

unsafe extern "system" fn low_level_mouse_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    let start = Instant::now();

    let result = (|| {
        if n_code >= 0 && HOOK_ENABLED.load(Ordering::Relaxed) {
            let msg = w_param.0 as u32;

            // 1. Outside Click Detection: close menu if user clicks outside the radial menu bounds
            let mut is_outside_click = false;
            if MENU_OPEN.load(Ordering::Relaxed)
                && (msg == WM_LBUTTONDOWN || msg == WM_RBUTTONDOWN || msg == WM_MBUTTONDOWN)
            {
                let ms_hook = *(l_param.0 as *const MSLLHOOKSTRUCT);
                let click_x = ms_hook.pt.x;
                let click_y = ms_hook.pt.y;

                let menu_x = MENU_POS_X.load(Ordering::Relaxed);
                let menu_y = MENU_POS_Y.load(Ordering::Relaxed);
                let half = MENU_HALF_SIZE.load(Ordering::Relaxed);
                let radius = MENU_RADIUS.load(Ordering::Relaxed);

                // Circular menu centered at (menu_x + half, menu_y + half) in physical pixels
                let center_x = menu_x + half;
                let center_y = menu_y + half;
                let dx = click_x - center_x;
                let dy = click_y - center_y;
                let dist_sq = dx * dx + dy * dy;

                // If click is outside the scaled circular menu radius:
                if dist_sq > radius * radius {
                    is_outside_click = true;
                    if MENU_OPEN.swap(false, Ordering::Relaxed) {
                        send_mouse_event(MouseEvent::OutsideClick);
                    }
                }
            }

            // 2. Middle Mouse Button Activation:
            // Desktop: MiddleClick; File Explorer: Shift+MiddleClick (preserves Win11 tabs).
            if MIDDLE_CLICK_ENABLED.load(Ordering::Relaxed)
                && !is_outside_click
                && !MENU_OPEN.load(Ordering::Relaxed)
                && msg == WM_MBUTTONDOWN
            {
                let ms_hook = *(l_param.0 as *const MSLLHOOKSTRUCT);
                if is_desktop_or_explorer_point(ms_hook.pt) {
                    WAS_MBUTTON_DOWN.store(true, Ordering::Relaxed);
                    MBUTTON_DOWN_POS_X.store(ms_hook.pt.x, Ordering::Relaxed);
                    MBUTTON_DOWN_POS_Y.store(ms_hook.pt.y, Ordering::Relaxed);
                    // Swallow WM_MBUTTONDOWN so Desktop/Explorer doesn't start auto-scroll
                    return LRESULT(1);
                }
            }

            if msg == WM_MBUTTONUP {
                let was_down = WAS_MBUTTON_DOWN.swap(false, Ordering::Relaxed);
                if was_down {
                    let ms_hook = *(l_param.0 as *const MSLLHOOKSTRUCT);
                    let start_x = MBUTTON_DOWN_POS_X.load(Ordering::Relaxed);
                    let start_y = MBUTTON_DOWN_POS_Y.load(Ordering::Relaxed);
                    let dx = ms_hook.pt.x - start_x;
                    let dy = ms_hook.pt.y - start_y;

                    // Small tolerance for mouse jitter during click (<= 25px)
                    if dx * dx + dy * dy <= 25 * 25 {
                        send_mouse_event(MouseEvent::MiddleClick {
                            x: ms_hook.pt.x,
                            y: ms_hook.pt.y,
                        });
                    }

                    // Swallow WM_MBUTTONUP to cleanly pair with the swallowed WM_MBUTTONDOWN
                    return LRESULT(1);
                }
            } else if msg == WM_LBUTTONDOWN || msg == WM_RBUTTONDOWN {
                // Clear any pending middle-click state if other buttons are pressed
                WAS_MBUTTON_DOWN.store(false, Ordering::Relaxed);
            }
        }

        CallNextHookEx(None, n_code, w_param, l_param)
    })();

    LAST_HOOK_DURATION_NS.store(start.elapsed().as_nanos() as u64, Ordering::Relaxed);
    result
}
