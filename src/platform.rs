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

pub fn place(clock: &Clock, s: &Settings) {
    let window = clock.window();
    let (width, height) = s.dimensions;
    window.set_size(LogicalSize::new(width as f32, height as f32));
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
