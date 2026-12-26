use crate::about::AboutView;
use crate::dock::{AppId, Dock};
use crate::msettings::{AppSettings, SettingsView};
use crate::mweb::WebViewPage;
use crate::start_menu::{StartMenu, StartMenuAction, StartMenuHost};
use chrono::Local;
use gpui::{
    Bounds, Context, Entity, MouseButton, ObjectFit, Pixels, Point, Render, Size, Window, deferred,
    div, img, point, prelude::*, px, rgb, rgba, size,
};
use std::{path::PathBuf, time::Duration, time::Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveWindow {
    About,
    Settings,
    Browser,
}

pub struct DesktopCanvas {
    pub settings: AppSettings,
    wallpaper: PathBuf,
    current_time: String,
    start_menu: StartMenu,

    // Browser window state (lazily initialized on first open)
    web_view: Option<Entity<WebViewPage>>,
    web_open: bool,
    web_minimized: bool,
    web_maximized: bool,
    web_min_anim: f32,
    web_last_frame: Option<Instant>,
    web_pos: Point<Pixels>,

    // About window state
    show_about: bool,
    about_minimized: bool,
    about_maximized: bool,
    about_prev_pos: Option<Point<Pixels>>,
    about_min_anim: f32,
    about_last_frame: Option<Instant>,
    about_pos: Point<Pixels>,
    about_view: Entity<AboutView>,

    // Settings window state
    show_settings: bool,
    settings_minimized: bool,
    settings_maximized: bool,
    settings_min_anim: f32,
    settings_last_frame: Option<Instant>,
    settings_pos: Point<Pixels>,
    settings_view: Entity<SettingsView>,

    // Shared drag state
    dragging_window: Option<ActiveWindow>,
    dragging_offset: Option<Point<Pixels>>,

    pub dock: Dock,
}

impl StartMenuHost for DesktopCanvas {
    fn close_start_menu(&mut self, cx: &mut Context<Self>) {
        if self.start_menu.is_open {
            self.start_menu.close();
            cx.notify();
        }
    }

    fn set_start_menu_category(&mut self, index: usize, cx: &mut Context<Self>) {
        self.start_menu.selected_category = index;
        cx.notify();
    }
}

impl DesktopCanvas {
    pub fn new(wallpaper: PathBuf, cx: &mut Context<Self>) -> Self {
        let settings = AppSettings::load();
        let current_time = Self::format_now(&settings);

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let updated = this.update(cx, |canvas, cx| {
                    canvas.current_time = Self::format_now(&canvas.settings);
                    cx.notify();
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();

        // --- AboutView entity ---
        let close_entity = cx.entity().clone();
        let min_entity = cx.entity().clone();
        let max_entity = cx.entity().clone();
        let drag_entity = cx.entity().clone();
        let about_view = cx.new(|_| {
            AboutView::new(
                move |_ev, _window, cx| {
                    close_entity.update(cx, |desktop, cx| {
                        desktop.show_about = false;
                        desktop.about_minimized = false;
                        desktop.about_maximized = false;
                        desktop.about_prev_pos = None;
                        desktop.about_min_anim = 1.0;
                        desktop.about_last_frame = None;
                        desktop.dragging_window = None;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                move |_ev, _window, cx| {
                    min_entity.update(cx, |desktop, cx| {
                        desktop.about_minimized = true;
                        desktop.dragging_window = None;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                move |is_maximized, _window, cx| {
                    max_entity.update(cx, |desktop, cx| {
                        desktop.about_maximized = is_maximized;
                        desktop.dragging_window = None;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                move |ev, _window, cx| {
                    drag_entity.update(cx, |desktop, _cx| {
                        if !desktop.about_maximized {
                            desktop.dragging_window = Some(ActiveWindow::About);
                            desktop.dragging_offset = Some(point(
                                ev.position.x - desktop.about_pos.x,
                                ev.position.y - desktop.about_pos.y,
                            ));
                        }
                    });
                },
            )
        });

        // --- SettingsView entity ---
        let s_close_entity = cx.entity().clone();
        let s_min_entity = cx.entity().clone();
        let s_max_entity = cx.entity().clone();
        let s_drag_entity = cx.entity().clone();
        let s_change_entity = cx.entity().clone();
        let initial_settings = settings.clone();
        let settings_view = cx.new(|_| {
            SettingsView::new(
                initial_settings,
                move |_ev, _window, cx| {
                    s_close_entity.update(cx, |desktop, cx| {
                        desktop.show_settings = false;
                        desktop.settings_minimized = false;
                        desktop.settings_maximized = false;
                        desktop.settings_min_anim = 1.0;
                        desktop.settings_last_frame = None;
                        desktop.dragging_window = None;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                move |_ev, _window, cx| {
                    s_min_entity.update(cx, |desktop, cx| {
                        desktop.settings_minimized = true;
                        desktop.dragging_window = None;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                move |is_maximized, _window, cx| {
                    s_max_entity.update(cx, |desktop, cx| {
                        desktop.settings_maximized = is_maximized;
                        desktop.dragging_window = None;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                move |ev, _window, cx| {
                    s_drag_entity.update(cx, |desktop, _cx| {
                        if !desktop.settings_maximized {
                            desktop.dragging_window = Some(ActiveWindow::Settings);
                            desktop.dragging_offset = Some(point(
                                ev.position.x - desktop.settings_pos.x,
                                ev.position.y - desktop.settings_pos.y,
                            ));
                        }
                    });
                },
                move |new_settings, _window, cx| {
                    s_change_entity.update(cx, |desktop, cx| {
                        desktop.settings = new_settings.clone();
                        desktop.current_time = Self::format_now(&desktop.settings);
                        cx.notify();
                    });
                },
            )
        });

        Self {
            settings,
            wallpaper,
            current_time,
            start_menu: StartMenu::new(),

            web_view: None,
            web_open: false,
            web_minimized: false,
            web_maximized: false,
            web_min_anim: 1.0,
            web_last_frame: None,
            web_pos: point(px(260.0), px(120.0)),

            show_about: false,
            about_minimized: false,
            about_maximized: false,
            about_prev_pos: None,
            about_min_anim: 1.0,
            about_last_frame: None,
            about_pos: point(px(300.0), px(200.0)),
            about_view,

            show_settings: false,
            settings_minimized: false,
            settings_maximized: false,
            settings_min_anim: 1.0,
            settings_last_frame: None,
            settings_pos: point(px(340.0), px(160.0)),
            settings_view,

            dragging_window: None,
            dragging_offset: None,
            dock: Dock::new(),
        }
    }

    fn ensure_web_view(
        &mut self,
        desktop_entity: Entity<Self>,
        cx: &mut gpui::App,
    ) -> Entity<WebViewPage> {
        if let Some(ref view) = self.web_view {
            return view.clone();
        }

        let b_close_entity = desktop_entity.clone();
        let b_min_entity = desktop_entity.clone();
        let b_max_entity = desktop_entity.clone();
        let b_drag_entity = desktop_entity;

        let view = cx.new(|cx| {
            WebViewPage::new(
                move |_ev, _window, cx| {
                    b_close_entity.update(cx, |desktop, cx| {
                        desktop.web_open = false;
                        desktop.web_minimized = false;
                        desktop.web_maximized = false;
                        desktop.web_min_anim = 1.0;
                        desktop.web_last_frame = None;
                        desktop.web_view = None; // Drop destroys native WebView2 child HWND
                        desktop.dragging_window = None;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                move |_ev, _window, cx| {
                    b_min_entity.update(cx, |desktop, cx| {
                        desktop.web_minimized = true;
                        desktop.dragging_window = None;
                        desktop.dragging_offset = None;
                        if let Some(ref v) = desktop.web_view {
                            v.update(cx, |page, _| page.set_visible(false));
                        }
                        cx.notify();
                    });
                },
                move |_ev, _window, cx| {
                    b_max_entity.update(cx, |desktop, cx| {
                        desktop.web_maximized = !desktop.web_maximized;
                        desktop.dragging_window = None;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                move |ev, _window, cx| {
                    b_drag_entity.update(cx, |desktop, _cx| {
                        if !desktop.web_maximized {
                            desktop.dragging_window = Some(ActiveWindow::Browser);
                            desktop.dragging_offset = Some(point(
                                ev.position.x - desktop.web_pos.x,
                                ev.position.y - desktop.web_pos.y,
                            ));
                        }
                    });
                },
                cx,
            )
        });
        self.web_view = Some(view.clone());
        view
    }

    fn center_about(&mut self, viewport: Size<Pixels>, bar_height: Pixels) {
        let about_size = AboutView::default_size(viewport);
        let center_x = ((viewport.width - about_size.width) / 2.0).max(px(0.0));
        let center_y = (((viewport.height - bar_height - about_size.height) / 2.0) + bar_height)
            .max(bar_height);
        self.about_pos = point(center_x, center_y);
    }

    fn center_settings(&mut self, viewport: Size<Pixels>, bar_height: Pixels) {
        let settings_size = SettingsView::default_size(viewport);
        let center_x = ((viewport.width - settings_size.width) / 2.0).max(px(0.0));
        let center_y = (((viewport.height - bar_height - settings_size.height) / 2.0) + bar_height)
            .max(bar_height);
        self.settings_pos = point(center_x, center_y);
    }

    fn center_browser(&mut self, viewport: Size<Pixels>, bar_height: Pixels) {
        let browser_size = WebViewPage::default_size(viewport);
        let center_x = ((viewport.width - browser_size.width) / 2.0).max(px(0.0));
        let center_y = (((viewport.height - bar_height - browser_size.height) / 2.0) + bar_height)
            .max(bar_height);
        self.web_pos = point(center_x, center_y);
    }

    fn format_now(settings: &AppSettings) -> String {
        let fmt = match (settings.use_24h_clock, settings.show_seconds) {
            (true, true) => "%a %b %d  %H:%M:%S",
            (true, false) => "%a %b %d  %H:%M",
            (false, true) => "%a %b %d  %-I:%M:%S %p",
            (false, false) => "%a %b %d  %-I:%M %p",
        };
        Local::now().format(fmt).to_string()
    }

    fn bar_height(window: &Window) -> gpui::Pixels {
        (window.viewport_size().height * 0.022).clamp(px(26.0), px(40.0))
    }
    fn step_min_anim(
        minimized: bool,
        anim: &mut f32,
        last_frame: &mut Option<Instant>,
        window: &mut Window,
    ) {
        let target = if minimized { 1.0 } else { 0.0 };
        if (*anim - target).abs() > 0.001 {
            let now = Instant::now();
            let dt = last_frame
                .map(|prev| now.duration_since(prev).as_secs_f32())
                .unwrap_or(0.016)
                .min(0.05);
            *last_frame = Some(now);
            let speed = 1.0 / 0.22; // 220ms transition
            if target > *anim {
                *anim = (*anim + dt * speed).min(1.0);
            } else {
                *anim = (*anim - dt * speed).max(0.0);
            }
            window.request_animation_frame();
        } else {
            *anim = target;
            *last_frame = None;
        }
    }
    fn render_menu_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar_height = Self::bar_height(window);
        let menu_open = self.start_menu.is_open;
        let bar_bg = rgba(0x1d1f24eb);
        let border_color = rgb(0x2e323b);
        let active_bg = rgb(0x363b45);
        let text_white = rgb(0xffffff);
        div()
            .w_full()
            .h(bar_height)
            .px(px(12.0))
            .bg(bar_bg)
            .border_b_2()
            .border_color(border_color)
            .flex()
            .items_center()
            .justify_between()
            .text_xs()
            .text_color(text_white)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .text_size(px(17.0))
                    .child(
                        div()
                            .id("mbir-menu-btn")
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .when(menu_open, |el| el.bg(active_bg))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _event, _window, cx| {
                                    cx.stop_propagation();
                                    this.start_menu.toggle();
                                    cx.notify();
                                }),
                            )
                            .child("M-Bir"),
                    )
                    .child(self.menu_item("File"))
                    .child(self.menu_item("Edit"))
                    .child(self.menu_item("View")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .px(px(8.0))
                    .py(px(2.0))
                    .text_size(px(18.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(text_white)
                    .child(self.current_time.clone()),
            )
    }
    fn menu_item(&self, label: &'static str) -> impl IntoElement {
        div()
            .px(px(8.0))
            .py(px(2.0))
            .rounded(px(4.0))
            .text_color(rgb(0xffffff))
            .cursor_pointer()
            .hover(|style| style.bg(rgba(0xffffff1a)))
            .child(label)
    }
}
impl Render for DesktopCanvas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let bar_height = (viewport.height * 0.022).clamp(px(26.0), px(40.0));
        let desktop_for_menu = cx.entity().clone();
        let desktop_for_dock = cx.entity().clone();
        let about_size = if self.about_maximized {
            size(viewport.width, viewport.height - bar_height)
        } else {
            AboutView::default_size(viewport)
        };
        let settings_size = if self.settings_maximized {
            size(viewport.width, viewport.height - bar_height)
        } else {
            SettingsView::default_size(viewport)
        };
        let browser_size = if self.web_maximized {
            size(viewport.width, viewport.height - bar_height)
        } else {
            WebViewPage::default_size(viewport)
        };
        // Sync running state and collect open window bounds for dock intellihide
        self.dock.set_running(AppId::About, self.show_about);
        self.dock.set_running(AppId::Settings, self.show_settings);
        self.dock.set_running(AppId::Browser, self.web_open);
        let mut open_window_rects = Vec::new();
        if self.show_about && !self.about_minimized {
            open_window_rects.push(Bounds {
                origin: if self.about_maximized {
                    point(px(0.0), bar_height)
                } else {
                    self.about_pos
                },
                size: about_size,
            });
        }
        if self.show_settings && !self.settings_minimized {
            open_window_rects.push(Bounds {
                origin: if self.settings_maximized {
                    point(px(0.0), bar_height)
                } else {
                    self.settings_pos
                },
                size: settings_size,
            });
        }
        if self.web_open && !self.web_minimized {
            open_window_rects.push(Bounds {
                origin: if self.web_maximized {
                    point(px(0.0), bar_height)
                } else {
                    self.web_pos
                },
                size: browser_size,
            });
        }
        Self::step_min_anim(
            self.about_minimized,
            &mut self.about_min_anim,
            &mut self.about_last_frame,
            window,
        );
        Self::step_min_anim(
            self.settings_minimized,
            &mut self.settings_min_anim,
            &mut self.settings_last_frame,
            window,
        );
        Self::step_min_anim(
            self.web_minimized,
            &mut self.web_min_anim,
            &mut self.web_last_frame,
            window,
        );

        #[cfg(target_os = "windows")]
        if self.web_open && !self.web_minimized {
            use raw_window_handle::HasWindowHandle;
            use windows_sys::Win32::Foundation::POINT;
            use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
            use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

            if let Ok(handle) = HasWindowHandle::window_handle(window) {
                if let raw_window_handle::RawWindowHandle::Win32(win32) = handle.as_raw() {
                    let mut pt = POINT { x: 0, y: 0 };
                    unsafe {
                        if GetCursorPos(&mut pt) != 0 {
                            ScreenToClient(win32.hwnd.get() as *mut core::ffi::c_void, &mut pt);
                        }
                    }
                    let sf = window.scale_factor();
                    let logical_y = px(pt.y as f32 / sf);
                    let trigger_h = if self.dock.edge_hovered || self.dock.progress > 0.05 {
                        px(155.0)
                    } else {
                        px(24.0)
                    };
                    let in_dock_zone =
                        logical_y >= (viewport.height - trigger_h) && logical_y <= viewport.height;

                    if self.dock.edge_hovered != in_dock_zone {
                        self.dock.set_edge_hovered(in_dock_zone);
                    }
                    window.request_animation_frame();
                }
            }
        }

        if let Some(ref web_view) = self.web_view {
            let show_native_webview = self.web_open
                && !self.web_minimized
                && self.web_min_anim < 0.05
                && !self.start_menu.is_open;
            let dock_visible = self.dock.is_visible(viewport, &open_window_rects);
            let target_dock_h = if dock_visible { px(115.0) } else { px(20.0) };

            web_view.update(cx, |view, _| {
                view.set_dock_occluded(target_dock_h, window);
                view.set_visible(show_native_webview);
            });
        }

        // Hide native WebView2 child HWND when minimized, animating, or occluded by Start Menu
        if let Some(ref web_view) = self.web_view {
            let show_native_webview = self.web_open
                && !self.web_minimized
                && self.web_min_anim < 0.05
                && !self.start_menu.is_open;
            let target_dock_h = if self.dock.progress > 0.05 {
                px(115.0)
            } else {
                px(12.0)
            };
            web_view.update(cx, |view, cx| {
                if view.bottom_occluded != target_dock_h {
                    view.bottom_occluded = target_dock_h;
                    cx.notify(); // Ensures full-screen/maximized WebViewPage immediately re-layouts
                }
                view.set_visible(show_native_webview);
            });
        }

        self.dock
            .update_animation(viewport, &open_window_rects, window);
        // Sync WebView2 visibility & bottom dock clearance using live is_visible()
        if let Some(ref web_view) = self.web_view {
            let show_native_webview = self.web_open
                && !self.web_minimized
                && self.web_min_anim < 0.05
                && !self.start_menu.is_open;
            let dock_visible = self.dock.is_visible(viewport, &open_window_rects);
            let target_dock_h = if dock_visible { px(115.0) } else { px(16.0) };

            web_view.update(cx, |view, cx| {
                if view.bottom_occluded != target_dock_h {
                    view.bottom_occluded = target_dock_h;
                    cx.notify();
                }
                view.set_visible(show_native_webview);
            });
        }
        let start_menu_layer = self.start_menu.render(
            px(12.0),
            bar_height,
            viewport,
            cx,
            move |this, action, _window, cx| match action {
                StartMenuAction::OpenAbout => {
                    if !this.show_about {
                        this.center_about(viewport, bar_height);
                        this.about_min_anim = 1.0;
                        this.about_last_frame = None;
                    }
                    this.show_about = true;
                    this.about_minimized = false;
                }
                StartMenuAction::OpenBrowser => {
                    this.ensure_web_view(desktop_for_menu.clone(), cx);
                    if !this.web_open {
                        this.center_browser(viewport, bar_height);
                        this.web_min_anim = 1.0;
                        this.web_last_frame = None;
                    }
                    this.web_open = true;
                    this.web_minimized = false;
                }
                StartMenuAction::OpenSettings => {
                    if !this.show_settings {
                        this.center_settings(viewport, bar_height);
                        this.settings_min_anim = 1.0;
                        this.settings_last_frame = None;
                    }
                    this.show_settings = true;
                    this.settings_minimized = false;
                }
                StartMenuAction::ShutdownSystem => {
                    StartMenu::trigger_system_shutdown();
                }
                StartMenuAction::QuitShell => {
                    cx.quit();
                }
            },
        );
        div()
            .relative()
            .size_full()
            .bg(rgb(0x121212))
            .on_mouse_move(
                cx.listener(move |this, ev: &gpui::MouseMoveEvent, _window, cx| {
                    if let (Some(active), Some(offset)) =
                        (this.dragging_window, this.dragging_offset)
                    {
                        let new_x =
                            (ev.position.x - offset.x).clamp(px(0.0), viewport.width - px(80.0));
                        let new_y = (ev.position.y - offset.y)
                            .clamp(bar_height, viewport.height - px(32.0));
                        match active {
                            ActiveWindow::About => this.about_pos = point(new_x, new_y),
                            ActiveWindow::Settings => this.settings_pos = point(new_x, new_y),
                            ActiveWindow::Browser => this.web_pos = point(new_x, new_y),
                        }
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev, _window, _cx| {
                    this.dragging_window = None;
                    this.dragging_offset = None;
                }),
            )
            // 1. Wallpaper
            .child(
                img(self.wallpaper.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
            // 2. Main Desktop Layout
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(self.render_menu_bar(window, cx))
                    .child(div().relative().flex_1().w_full()),
            )
            // 3a. About Window
            .when(self.show_about && self.about_min_anim < 0.999, |this| {
                let t = self.about_min_anim;
                let eased = if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                };
                let scale = 1.0 - 0.9 * eased;
                let scaled_w = about_size.width * scale;
                let scaled_h = about_size.height * scale;
                let dock_target_x = viewport.width * 0.5 - scaled_w * 0.5;
                let dock_target_y = viewport.height - px(28.0) - scaled_h * 0.5;
                let base_pos = self.about_pos;
                let cur_x = base_pos.x + (dock_target_x - base_pos.x) * eased;
                let cur_y = base_pos.y + (dock_target_y - base_pos.y) * eased;
                self.about_view.update(cx, |view, _| {
                    view.origin = base_pos;
                    view.scale = scale;
                    view.maximized = self.about_maximized;
                });
                this.child(
                    div()
                        .absolute()
                        .left(cur_x)
                        .top(cur_y)
                        .opacity(1.0 - 0.85 * eased)
                        .child(self.about_view.clone()),
                )
            })
            // 3b. Settings Window
            .when(
                self.show_settings && self.settings_min_anim < 0.999,
                |this| {
                    let t = self.settings_min_anim;
                    let eased = if t < 0.5 {
                        4.0 * t * t * t
                    } else {
                        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                    };
                    let scale = 1.0 - 0.9 * eased;
                    let scaled_w = settings_size.width * scale;
                    let scaled_h = settings_size.height * scale;
                    let dock_target_x = viewport.width * 0.5 - scaled_w * 0.5;
                    let dock_target_y = viewport.height - px(28.0) - scaled_h * 0.5;
                    let base_pos = self.settings_pos;
                    let cur_x = base_pos.x + (dock_target_x - base_pos.x) * eased;
                    let cur_y = base_pos.y + (dock_target_y - base_pos.y) * eased;
                    self.settings_view.update(cx, |view, _| {
                        view.origin = base_pos;
                        view.scale = scale;
                        view.maximized = self.settings_maximized;
                    });
                    this.child(
                        div()
                            .absolute()
                            .left(cur_x)
                            .top(cur_y)
                            .opacity(1.0 - 0.85 * eased)
                            .child(self.settings_view.clone()),
                    )
                },
            )
            // 3c. Browser Window
            .when(self.web_open && self.web_min_anim < 0.999, |this| {
                let Some(ref web_view) = self.web_view else {
                    return this;
                };
                let t = self.web_min_anim;
                let eased = if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                };
                let scale = 1.0 - 0.9 * eased;
                let scaled_w = browser_size.width * scale;
                let scaled_h = browser_size.height * scale;
                let dock_target_x = viewport.width * 0.5 - scaled_w * 0.5;
                let dock_target_y = viewport.height - px(28.0) - scaled_h * 0.5;
                let base_pos = self.web_pos;
                let cur_x = base_pos.x + (dock_target_x - base_pos.x) * eased;
                let cur_y = base_pos.y + (dock_target_y - base_pos.y) * eased;
                web_view.update(cx, |view, _| {
                    view.origin = base_pos;
                    view.scale = scale;
                    view.maximized = self.web_maximized;
                });
                this.child(
                    div()
                        .absolute()
                        .left(cur_x)
                        .top(cur_y)
                        .opacity(1.0 - 0.85 * eased)
                        .child(web_view.clone()),
                )
            })
            // 4. Dock + Bottom Edge Hover Sensor
            .child(
                deferred(self.dock.render(
                    viewport,
                    &open_window_rects,
                    cx,
                    move |app_id, this, _window, cx| {
                        this.dock.trigger_click(app_id);
                        match app_id {
                            AppId::About => {
                                if !this.show_about {
                                    this.center_about(viewport, bar_height);
                                    this.show_about = true;
                                    this.about_minimized = false;
                                    this.about_min_anim = 1.0;
                                    this.about_last_frame = None;
                                } else if this.about_minimized {
                                    this.about_minimized = false;
                                } else {
                                    this.about_minimized = true;
                                }
                            }
                            AppId::Browser => {
                                this.ensure_web_view(desktop_for_dock.clone(), cx);
                                if !this.web_open {
                                    this.center_browser(viewport, bar_height);
                                    this.web_open = true;
                                    this.web_minimized = false;
                                    this.web_min_anim = 1.0;
                                    this.web_last_frame = None;
                                } else if this.web_minimized {
                                    this.web_minimized = false;
                                } else {
                                    this.web_minimized = true;
                                }
                            }
                            AppId::Settings => {
                                if !this.show_settings {
                                    this.center_settings(viewport, bar_height);
                                    this.show_settings = true;
                                    this.settings_minimized = false;
                                    this.settings_min_anim = 1.0;
                                    this.settings_last_frame = None;
                                } else if this.settings_minimized {
                                    this.settings_minimized = false;
                                } else {
                                    this.settings_minimized = true;
                                }
                            }
                        }
                        cx.notify();
                    },
                    |hovered, this, _window, cx| {
                        this.dock.set_edge_hovered(hovered);
                        cx.notify();
                    },
                    |hovered_id, this, _window, cx| {
                        this.dock.hovered_app = hovered_id;
                        cx.notify();
                    },
                ))
                .with_priority(1),
            )
            // 5. Start Menu Overlay
            .children(start_menu_layer)
    }
}
