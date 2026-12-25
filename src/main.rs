#![cfg_attr(windows, windows_subsystem = "windows")]
mod clock;
mod config;
mod platform;

use config::{Settings, rgb};
use slint::{
    Color, ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel,
    winit_030::{
        EventResult, WinitWindowAccessor,
        winit::{
            event::WindowEvent,
            keyboard::{Key, NamedKey},
        },
    },
};
use std::{cell::RefCell, rc::Rc, time::Duration};

slint::slint! {#[edition = "1.19"] export {Clock,Preferences} from "ui/app.slint";}

struct App {
    face: Clock,
    panel: Preferences,
    settings: RefCell<Settings>,
    zones: Vec<SharedString>,
    tick: Timer,
}

impl App {
    fn refresh(self: &Rc<Self>) {
        let (text, delay) = clock::read(jiff::Timestamp::now(), &self.settings.borrow().zone);
        self.face.set_value(text.into());
        if self.panel.window().is_visible() {
            self.update_preview_time();
        }
        self.tick
            .start(TimerMode::SingleShot, delay, self.callback(Self::refresh));
    }
    fn callback(self: &Rc<Self>, action: fn(&Rc<Self>)) -> impl Fn() + Clone + use<> {
        let weak = Rc::downgrade(self);
        move || {
            if let Some(app) = weak.upgrade() {
                action(&app);
            }
        }
    }
    fn style(&self) {
        let s = self.settings.borrow();
        self.face.set_pinned(s.pinned);
        self.face.set_points(s.size);
        self.face.set_ink(Color::from_argb_encoded(s.ink));
        self.face.set_paper(Color::from_argb_encoded(s.paper));
    }
    fn open(self: &Rc<Self>) {
        let p = &self.panel;
        let s = self.settings.borrow();
        let index = self.zones.iter().position(|z| z.as_str() == s.zone);
        p.set_zone_index(index.unwrap_or_default() as i32);
        p.set_points(s.size);
        p.set_foreground(format!("#{:06X}", s.ink & 0xffffff).into());
        p.set_backdrop(format!("#{:06X}", s.paper & 0xffffff).into());
        p.set_opacity_value((s.paper >> 24) as f32);
        p.set_pinned(s.pinned);
        p.set_about(false);
        p.set_confirm_reset(false);
        drop(s);
        self.preview();
        if let Err(e) = platform::show_panel(&self.face, p) {
            eprintln!("{e}");
        }
    }
    fn zone(&self) -> &str {
        let index = self.panel.get_zone_index() as usize;
        match index {
            0 => "",
            _ => self.zones.get(index).map_or("", SharedString::as_str),
        }
    }
    fn colors(&self) -> Option<(u32, u32)> {
        let p = &self.panel;
        Some((
            0xff000000 | rgb(&p.get_foreground())?,
            ((p.get_opacity_value().round() as u32) << 24) | rgb(&p.get_backdrop())?,
        ))
    }
    fn update_preview_time(&self) {
        self.panel
            .set_value(clock::read(jiff::Timestamp::now(), self.zone()).0.into());
    }
    fn preview(&self) {
        self.update_preview_time();
        let p = &self.panel;
        if let Some((ink, paper)) = self.colors() {
            p.set_preview_ink(Color::from_argb_encoded(ink));
            p.set_preview_paper(Color::from_argb_encoded(paper));
            p.set_error_text("".into());
        } else {
            p.set_error_text("Use six hex digits, e.g. #F7F6EF".into());
        }
    }
    fn apply(self: &Rc<Self>, reset: bool) {
        let p = &self.panel;
        let next = if reset {
            Settings::default()
        } else {
            let Some((ink, paper)) = self.colors() else {
                self.preview();
                return;
            };

            Settings {
                ink,
                paper,
                size: p.get_points(),
                pinned: p.get_pinned(),
                zone: self.zone().into(),
                ..self.snapshot()
            }
        };
        if next.save().is_err() {
            p.set_about(false);
            p.set_confirm_reset(false);
            p.set_error_text("Could not save config.xml".into());
            return;
        }
        self.settings.replace(next);
        self.style();
        if reset {
            platform::resize(&self.face, &self.settings.borrow());
            platform::place(&self.face, &self.settings.borrow());
        }
        let _ = p.hide();
        self.refresh();
    }
    fn snapshot(&self) -> Settings {
        let mut next = self.settings.borrow().clone();
        platform::capture(&self.face, &mut next);
        next
    }
    fn persist(self: &Rc<Self>) {
        let next = self.snapshot();
        if next != *self.settings.borrow() {
            if let Err(e) = next.save() {
                return eprintln!("{e}");
            }
            self.settings.replace(next);
        }
    }
    fn bind(self: &Rc<Self>) {
        let quit = || {
            let _ = slint::quit_event_loop();
        };
        self.panel.on_quit_app(quit);
        self.panel.window().on_winit_window_event(|window, event| {
            if let WindowEvent::KeyboardInput { event, .. } = event
                && event.state.is_pressed()
                && event.logical_key == Key::Named(NamedKey::Escape)
            {
                let _ = window.hide();
                return EventResult::PreventDefault;
            }
            EventResult::Propagate
        });
        let open = self.callback(Self::open);
        let pending = Timer::default();
        let delay = platform::double_click_delay();
        let last = std::cell::Cell::new((0.0, 0.0));
        self.face.on_preferences(move |x, y| {
            let (px, py) = last.replace((x, y));
            if pending.running() && (x - px).hypot(y - py) <= 6.0 {
                pending.stop();
                quit();
            } else {
                pending.start(TimerMode::SingleShot, delay, open.clone());
            }
        });
        let face = self.face.as_weak();
        self.face
            .on_move_window(move |resize| platform::drag(&face.unwrap(), resize));
        self.panel
            .on_update_preview(self.callback(|app| app.preview()));
        let weak = Rc::downgrade(self);
        self.panel.on_apply_settings(move |reset| {
            if let Some(app) = weak.upgrade() {
                app.apply(reset);
            }
        });
        let save = self.callback(Self::persist);
        let timer = Timer::default();
        let debounce = Duration::from_millis(350);
        self.face.window().on_winit_window_event(move |_, event| {
            if matches!(event, WindowEvent::Moved(_) | WindowEvent::Resized(_)) {
                timer.start(TimerMode::SingleShot, debounce, save.clone());
            }
            EventResult::Propagate
        });
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    slint::BackendSelector::new()
        .with_winit_window_attributes_hook(|attrs| attrs.with_active(false))
        .select()?;
    let mut zones: Vec<SharedString> = jiff::tz::db()
        .available()
        .map(|n| n.as_str().into())
        .collect();
    zones.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    zones.insert(0, "Local time".into());
    let app = Rc::new(App {
        face: Clock::new()?,
        panel: Preferences::new()?,
        settings: RefCell::new(Settings::load()?),
        zones,
        tick: Timer::default(),
    });
    app.panel
        .set_zones(ModelRc::new(VecModel::from(app.zones.clone())));
    let version = option_env!("CLOUCK_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
    app.panel.set_version(version.into());
    app.bind();
    app.style();
    app.refresh();
    let face = app.face.clone_strong();
    let initial = app.settings.borrow().clone();
    platform::resize(&face, &initial);
    face.show()?;
    // The native window may only become available once the event loop starts.
    slint::spawn_local(async move {
        if let Ok(window) = face.window().winit_window().await {
            platform::prepare(&window);
            platform::place(&face, &initial);
        }
    })?;
    slint::run_event_loop()?;
    app.persist();
    Ok(())
}
