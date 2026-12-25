use crate::{Clock, config::Settings};
use slint::{
    ComponentHandle, LogicalSize, PhysicalPosition,
    winit_030::{
        WinitWindowAccessor,
        winit::{self, window::ResizeDirection},
    },
};

pub fn drag(clock: &Clock, resize: bool) {
    clock.window().with_winit_window(|w| {
        if resize {
            let _ = w.drag_resize_window(ResizeDirection::SouthEast);
        } else {
            let _ = w.drag_window();
        }
    });
}

pub fn resize(clock: &Clock, s: &Settings) {
    let (width, height) = s.dimensions;
    clock
        .window()
        .set_size(LogicalSize::new(width as f32, height as f32));
}

pub fn place(clock: &Clock, s: &Settings) {
    let window = clock.window();
    window.with_winit_window(|w| {
        let size = w.outer_size();
        let reachable = |&(x, y): &(i32, i32)| {
            w.available_monitors().any(|m| {
                let a = m.position();
                let b = m.size();
                x.saturating_add(size.width as i32) > a.x + 32
                    && x < a.x + b.width as i32 - 32
                    && y.saturating_add(size.height as i32) > a.y + 24
                    && y < a.y + b.height as i32 - 24
            })
        };
        if let Some((x, y)) = s.position.filter(reachable) {
            window.set_position(PhysicalPosition::new(x, y));
        } else if let Some(m) = w.primary_monitor().or_else(|| w.current_monitor()) {
            let p = m.position();
            let margin = (20.0 * m.scale_factor()) as i32;
            let bottom = (72.0 * m.scale_factor()) as i32;
            window.set_position(PhysicalPosition::new(
                p.x + (m.size().width as i32 - size.width as i32 - margin).max(0),
                p.y + (m.size().height as i32 - size.height as i32 - bottom).max(0),
            ));
        }
    });
}

pub fn capture(clock: &Clock, s: &mut Settings) {
    clock.window().with_winit_window(|w| {
        if let Ok(pos) = w.outer_position() {
            s.position = Some((pos.x, pos.y));
        }
        let size = w.inner_size().to_logical::<i32>(w.scale_factor());
        if size.width > 0 && size.height > 0 {
            s.dimensions = (size.width, size.height);
        }
    });
}

#[cfg(windows)]
pub fn prepare(w: &winit::window::Window) {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    use winit::{
        platform::windows::WindowExtWindows,
        raw_window_handle::{HasWindowHandle, RawWindowHandle},
    };
    w.set_skip_taskbar(true);
    if let Ok(handle) = w.window_handle()
        && let RawWindowHandle::Win32(raw) = handle.as_raw()
    {
        let hwnd = raw.hwnd.get() as _;
        // The borrowed HWND is valid during this UI-thread callback. Keep unrelated style bits.
        unsafe {
            let flags = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(
                hwnd,
                GWL_EXSTYLE,
                flags | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize,
            );
        }
    }
}

#[cfg(target_os = "macos")]
pub fn prepare(w: &winit::window::Window) {
    use objc2::{msg_send, runtime::AnyObject};
    use winit::{
        platform::macos::WindowExtMacOS,
        raw_window_handle::{HasWindowHandle, RawWindowHandle},
    };
    w.set_has_shadow(false);
    if let Ok(handle) = w.window_handle()
        && let RawWindowHandle::AppKit(raw) = handle.as_raw()
    {
        // AppKit view and its owning window are borrowed on the main thread.
        unsafe {
            let view = &*raw.ns_view.cast::<AnyObject>().as_ptr();
            let window: *mut AnyObject = msg_send![view, window];
            if !window.is_null() {
                // CanJoinAllSpaces | Stationary | FullScreenAuxiliary
                let behavior: usize = 1 | (1 << 4) | (1 << 8);
                let _: () = msg_send![window,setCollectionBehavior:behavior];
            }
        }
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn prepare(_: &winit::window::Window) {}

pub fn double_click_delay() -> std::time::Duration {
    #[cfg(windows)]
    let ms = unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime() };
    #[cfg(not(windows))]
    let ms = 400u32;
    std::time::Duration::from_millis(ms.into())
}

fn centered(origin: i32, clock: u32, panel: u32, start: i32, span: i32) -> i32 {
    let offset = (clock as i32 - panel as i32) / 2;
    (origin + offset).clamp(start, start + (span - panel as i32).max(0))
}

pub fn show_panel(clock: &Clock, panel: &crate::Preferences) -> Result<(), slint::PlatformError> {
    let window = panel.window();
    let anchor = clock.window().position();
    let face = clock.window().size();
    window.set_position(anchor);
    panel.show()?;
    window.with_winit_window(|w| {
        if let Some(m) = clock
            .window()
            .with_winit_window(|c| c.current_monitor())
            .flatten()
        {
            let size = w.outer_size();
            let (x, y, width, height) = work_area(&m);
            w.set_outer_position(winit::dpi::PhysicalPosition::new(
                centered(anchor.x, face.width, size.width, x, width),
                centered(anchor.y, face.height, size.height, y, height),
            ));
        }
        w.focus_window();
    });
    Ok(())
}

fn work_area(m: &winit::monitor::MonitorHandle) -> (i32, i32, i32, i32) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Graphics::Gdi::*;
        use winit::platform::windows::MonitorHandleExtWindows;
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // Query the monitor's usable rectangle, excluding the taskbar.
        unsafe {
            if GetMonitorInfoW(m.hmonitor() as _, &mut info) != 0 {
                let r = info.rcWork;
                return (r.left, r.top, r.right - r.left, r.bottom - r.top);
            }
        }
    }
    let p = m.position();
    (p.x, p.y, m.size().width as i32, m.size().height as i32)
}

#[test]
fn panel_bounds() {
    assert_eq!(centered(320, 200, 420, 0, 1920), 210);
    assert_eq!(centered(500, 76, 558, 0, 1040), 259);
    assert_eq!(centered(960, 76, 600, 0, 1040), 440);
    assert_eq!(centered(-210, 200, 420, -1920, 1920), -420);
    assert_eq!(centered(-1900, 200, 420, -1920, 1920), -1920);
    assert_eq!(centered(500, 200, 600, 100, 400), 100);
}
