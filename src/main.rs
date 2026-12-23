#![cfg_attr(windows, windows_subsystem = "windows")]
mod clock;
mod config;
mod platform;

use config::{Settings, rgb};
use slint::{
    Color, ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel,
    winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent},
};
use std::{cell::RefCell, rc::Rc, time::Duration};

slint::slint! {#[edition = "1.19"] export {Clock,Preferences} from "ui/app.slint";}

struct App {
    face: Clock,
    panel: Preferences,
    settings: RefCell<Settings>,
    zones: Vec<SharedString>,
    tick: Timer,
    save_timer: Timer,
}

impl App {
    fn refresh(self: &Rc<Self>) {
        let now = jiff::Timestamp::now();
        let (text, delay) = clock::read(now, &self.settings.borrow().zone);
        self.face.set_value(text.into());
        if self.panel.window().is_visible() {
            self.update_preview_time();
        }
        let weak = Rc::downgrade(self);
        self.tick.start(TimerMode::SingleShot, delay, move || {
            if let Some(app) = weak.upgrade() {
                app.refresh();
            }
        });
    }
    fn style(&self) {
        let s = self.settings.borrow();
        self.face.set_pinned(s.pinned);
        self.face.set_points(s.size);
        self.face.set_ink(Color::from_argb_encoded(s.ink));
        self.face.set_paper(Color::from_argb_encoded(s.paper));
    }
    fn open(&self) {
        let p = &self.panel;
        let s = self.settings.borrow();
        p.set_zone_index(
            self.zones
                .iter()
                .position(|z| z.as_str() == s.zone)
                .unwrap_or(0) as i32,
        );
        p.set_points(s.size);
        p.set_foreground(format!("#{:06X}", s.ink & 0xffffff).into());
        p.set_backdrop(format!("#{:06X}", s.paper & 0xffffff).into());
        p.set_opacity_value((s.paper >> 24) as f32);
        p.set_pinned(s.pinned);
        p.set_about(false);
        p.set_confirm_reset(false);
        drop(s);
        self.preview();
        if let Err(e) = p.show() {
            eprintln!("{e}");
        }
        p.window().with_winit_window(|w| w.focus_window());
    }
    fn zone(&self) -> &str {
        self.zones
            .get(self.panel.get_zone_index() as usize)
            .filter(|_| self.panel.get_zone_index() > 0)
            .map(|s| s.as_str())
            .unwrap_or("")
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
            let mut s = self.settings.borrow().clone();
            platform::capture(&self.face, &mut s);
            Settings {
                ink,
                paper,
                size: p.get_points(),
                pinned: p.get_pinned(),
                zone: self.zone().into(),
                ..s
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
            platform::place(&self.face, &self.settings.borrow());
        }
        let _ = p.hide();
        self.refresh();
    }
    fn persist(&self) {
        let mut next = self.settings.borrow().clone();
        platform::capture(&self.face, &mut next);
        if next != *self.settings.borrow() {
            match next.save() {
                Ok(()) => {
                    self.settings.replace(next);
                }
                Err(e) => eprintln!("{e}"),
            }
        }
    }
    fn bind(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.face.on_preferences(move || {
            if let Some(app) = weak.upgrade() {
                app.open()
            }
        });
        let face = self.face.as_weak();
        self.face.on_move_window(move |resize| {
            if let Some(face) = face.upgrade() {
                platform::drag(&face, resize)
            }
        });
        let weak = Rc::downgrade(self);
        self.panel.on_update_preview(move || {
            if let Some(app) = weak.upgrade() {
                app.preview()
            }
        });
        let weak = Rc::downgrade(self);
        self.panel.on_apply_settings(move |reset| {
            if let Some(app) = weak.upgrade() {
                app.apply(reset)
            }
        });
        self.panel.on_quit_app(|| {
            let _ = slint::quit_event_loop();
        });
        let weak = Rc::downgrade(self);
        self.face.window().on_winit_window_event(move |_, event| {
            if matches!(event, WindowEvent::Moved(_) | WindowEvent::Resized(_))
                && let Some(app) = weak.upgrade()
            {
                let weak = weak.clone();
                app.save_timer.start(
                    TimerMode::SingleShot,
                    Duration::from_millis(350),
                    move || {
                        if let Some(app) = weak.upgrade() {
                            app.persist()
                        }
                    },
                );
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
        save_timer: Timer::default(),
    });
    app.panel
        .set_zones(ModelRc::new(VecModel::from(app.zones.clone())));
    app.bind();
    app.style();
    app.refresh();
    app.face.show()?;
    app.face.window().with_winit_window(platform::prepare);
    platform::place(&app.face, &app.settings.borrow());
    slint::run_event_loop()?;
    app.persist();
    Ok(())
}
