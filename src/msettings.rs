use crate::about::AboutView;
use crate::master_window::MasterWindow;
use gpui::prelude::FluentBuilder;
use gpui::{
    ClickEvent, Context, Entity, MouseDownEvent, Pixels, Point, Render, Size, Window, div, point,
    prelude::*, px, rgb, rgba,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppSettings {
    pub use_24h_clock: bool,
    pub show_seconds: bool,
    pub auto_hide_dock: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            use_24h_clock: true,
            show_seconds: false,
            auto_hide_dock: false,
        }
    }
}

impl AppSettings {
    fn config_path() -> PathBuf {
        let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("mbir");
        let _ = fs::create_dir_all(&path);
        path.push("settings.json");
        path
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str(&data) {
                return parsed;
            }
        }
        let default = Self::default();
        default.save();
        default
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsCategory {
    Appearance,
    DockAndBar,
    DateAndTime,
    System,
}

impl SettingsCategory {
    fn all() -> &'static [Self] {
        &[
            Self::Appearance,
            Self::DockAndBar,
            Self::DateAndTime,
            Self::System,
        ]
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::DockAndBar => "Dock & Bar",
            Self::DateAndTime => "Date & Time",
            Self::System => "System",
        }
    }

    fn icon(&self) -> &'static str {
        match self {
            Self::Appearance => "◐",
            Self::DockAndBar => "▬",
            Self::DateAndTime => "◷",
            Self::System => "⚙",
        }
    }
}

pub struct SettingsView {
    pub origin: Point<Pixels>,
    pub scale: f32,
    pub maximized: bool,
    pub sidebar_open: bool,
    pub active_category: SettingsCategory,
    pub settings: AppSettings,

    on_close: Rc<dyn Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static>,
    on_minimize: Rc<dyn Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static>,
    on_maximize: Rc<dyn Fn(bool, &mut Window, &mut gpui::App) + 'static>,
    on_drag_start: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static>,
    on_settings_changed: Box<dyn Fn(&AppSettings, &mut Window, &mut gpui::App) + 'static>,
}

impl SettingsView {
    pub fn new(
        initial_settings: AppSettings,
        on_close: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
        on_minimize: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
        on_maximize: impl Fn(bool, &mut Window, &mut gpui::App) + 'static,
        on_drag_start: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
        on_settings_changed: impl Fn(&AppSettings, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        Self {
            origin: point(px(300.0), px(150.0)),
            scale: 1.0,
            maximized: false,
            sidebar_open: true,
            active_category: SettingsCategory::Appearance,
            settings: initial_settings,
            on_close: Rc::new(on_close),
            on_minimize: Rc::new(on_minimize),
            on_maximize: Rc::new(on_maximize),
            on_drag_start: Rc::new(on_drag_start),
            on_settings_changed: Box::new(on_settings_changed),
        }
    }

    pub fn default_size(viewport: Size<Pixels>) -> Size<Pixels> {
        AboutView::default_size(viewport)
    }

    fn ui_scale(&self, window: &Window) -> f32 {
        let viewport = window.viewport_size();
        let res_scale = (viewport.height / px(1080.0)).clamp(1.0, 1.5);
        self.scale * res_scale
    }

    fn mutate_setting<F>(&mut self, f: F, window: &mut Window, cx: &mut Context<Self>)
    where
        F: FnOnce(&mut AppSettings),
    {
        f(&mut self.settings);
        self.settings.save();
        (self.on_settings_changed)(&self.settings, window, cx);
        cx.notify();
    }

    fn render_sidebar(&self, ui_s: f32, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(4.0) * ui_s)
            .child(
                div()
                    .px(px(10.0) * ui_s)
                    .pb(px(6.0) * ui_s)
                    .text_size(px(12.0) * ui_s)
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(0x9ca3af))
                    .child("SETTINGS"),
            )
            .children(SettingsCategory::all().iter().map(|&cat| {
                let is_active = self.active_category == cat;
                div()
                    .id(cat.label())
                    .h(px(36.0) * ui_s)
                    .px(px(10.0) * ui_s)
                    .rounded(px(7.0) * ui_s)
                    .flex()
                    .items_center()
                    .gap(px(10.0) * ui_s)
                    .cursor_pointer()
                    .text_size(px(14.0) * ui_s)
                    .text_color(rgb(0xffffff))
                    .when(is_active, |el| {
                        el.bg(rgb(0x363b45)).font_weight(gpui::FontWeight::SEMIBOLD)
                    })
                    .when(!is_active, |el| el.hover(|s| s.bg(rgba(0xffffff14))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_category = cat;
                        cx.notify();
                    }))
                    .child(cat.icon())
                    .child(cat.label())
            }))
    }

    fn render_toggle_row(
        &self,
        id: &'static str,
        title: &'static str,
        subtitle: &'static str,
        checked: bool,
        ui_s: f32,
        on_toggle: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .w_full()
            .px(px(16.0) * ui_s)
            .py(px(12.0) * ui_s)
            .rounded(px(9.0) * ui_s)
            .bg(rgb(0x1d1f24))
            .border_1()
            .border_color(rgb(0x2e323b))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0) * ui_s)
            .text_left()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.0) * ui_s)
                    .child(
                        div()
                            .text_size(px(14.0) * ui_s)
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(rgb(0xffffff))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(12.0) * ui_s)
                            .text_color(rgb(0x9ca3af))
                            .child(subtitle),
                    ),
            )
            .child(
                div()
                    .id(id)
                    .w(px(44.0) * ui_s)
                    .h(px(24.0) * ui_s)
                    .rounded_full()
                    .p(px(2.5) * ui_s)
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .bg(if checked {
                        rgb(0x3b82f6)
                    } else {
                        rgb(0x363b45)
                    })
                    .when(checked, |el| el.justify_end())
                    .when(!checked, |el| el.justify_start())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_toggle(this, window, cx);
                    }))
                    .child(div().size(px(19.0) * ui_s).rounded_full().bg(rgb(0xffffff))),
            )
    }

    fn render_content(&self, ui_s: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let mut pane = div()
            .size_full()
            .p(px(10.0) * ui_s)
            .flex()
            .flex_col()
            .items_start()
            .justify_start()
            .text_left()
            .gap(px(14.0) * ui_s)
            .child(
                div()
                    .text_size(px(20.0) * ui_s)
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child(self.active_category.label()),
            );

        match self.active_category {
            SettingsCategory::Appearance => {
                pane = pane.child(
                    div()
                        .w_full()
                        .p(px(16.0) * ui_s)
                        .rounded(px(9.0) * ui_s)
                        .bg(rgb(0x1d1f24))
                        .border_1()
                        .border_color(rgb(0x2e323b))
                        .text_size(px(14.0) * ui_s)
                        .text_color(rgb(0xd1d5db))
                        .child("M-Bir Dark Theme is active across all windows and bars."),
                );
            }
            SettingsCategory::DockAndBar => {
                pane = pane.child(self.render_toggle_row(
                    "toggle-dock-autohide",
                    "Auto-hide Dock",
                    "Automatically hide the dock when windows overlap or when idle",
                    self.settings.auto_hide_dock,
                    ui_s,
                    |this, window, cx| {
                        this.mutate_setting(|s| s.auto_hide_dock = !s.auto_hide_dock, window, cx);
                    },
                    cx,
                ));
            }
            SettingsCategory::DateAndTime => {
                pane = pane
                    .child(self.render_toggle_row(
                        "toggle-24h-clock",
                        "24-Hour Clock",
                        "Display menu bar time in 24-hour format (e.g., 15:21)",
                        self.settings.use_24h_clock,
                        ui_s,
                        |this, window, cx| {
                            this.mutate_setting(|s| s.use_24h_clock = !s.use_24h_clock, window, cx);
                        },
                        cx,
                    ))
                    .child(self.render_toggle_row(
                        "toggle-seconds",
                        "Show Seconds",
                        "Include seconds in the top menu bar clock",
                        self.settings.show_seconds,
                        ui_s,
                        |this, window, cx| {
                            this.mutate_setting(|s| s.show_seconds = !s.show_seconds, window, cx);
                        },
                        cx,
                    ));
            }
            SettingsCategory::System => {
                pane = pane.child(
                    div()
                        .w_full()
                        .p(px(16.0) * ui_s)
                        .rounded(px(9.0) * ui_s)
                        .bg(rgb(0x1d1f24))
                        .border_1()
                        .border_color(rgb(0x2e323b))
                        .flex()
                        .flex_col()
                        .gap(px(6.0) * ui_s)
                        .child(
                            div()
                                .text_size(px(14.0) * ui_s)
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(rgb(0xffffff))
                                .child("Configuration Storage"),
                        )
                        .child(
                            div()
                                .text_size(px(12.0) * ui_s)
                                .text_color(rgb(0x9ca3af))
                                .child(format!("{}", AppSettings::config_path().display())),
                        ),
                );
            }
        }

        pane
    }
}
impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let base_size = Self::default_size(viewport);
        let ui_s = self.ui_scale(window);

        let on_close = Rc::clone(&self.on_close);
        let on_minimize = Rc::clone(&self.on_minimize);
        let on_maximize = Rc::clone(&self.on_maximize);
        let on_drag_start = Rc::clone(&self.on_drag_start);
        let was_maximized = self.maximized;
        let view_entity: Entity<Self> = cx.entity().clone();

        MasterWindow::new(self.render_content(ui_s, cx))
            .origin(self.origin)
            .size(base_size.width, base_size.height)
            .scale(self.scale)
            .maximized(self.maximized)
            .sidebar(self.sidebar_open, self.render_sidebar(ui_s, cx))
            .sidebar_width(px(195.0) * ui_s)
            .on_close(move |ev, win, cx| (on_close)(ev, win, cx))
            .on_minimize(move |ev, win, cx| (on_minimize)(ev, win, cx))
            .on_maximize(move |_ev, win, cx| (on_maximize)(!was_maximized, win, cx))
            .on_toggle_sidebar(move |_ev, _win, cx| {
                view_entity.update(cx, |this, cx| {
                    this.sidebar_open = !this.sidebar_open;
                    cx.notify();
                });
            })
            .on_drag_start(move |ev, win, cx| (on_drag_start)(ev, win, cx))
    }
}
