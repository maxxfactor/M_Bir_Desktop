use crate::about::AboutView;
use crate::dock::{AppId, Dock};
use crate::start_menu::{StartMenu, StartMenuAction, StartMenuHost};
use chrono::Local;
use gpui::{
    Bounds, Context, Entity, MouseButton, ObjectFit, Pixels, Point, Render, Size, Window, deferred,
    div, img, point, prelude::*, px, rgb, rgba, size,
};
use std::{path::PathBuf, time::Duration, time::Instant};

pub struct DesktopCanvas {
    wallpaper: PathBuf,
    current_time: String,
    start_menu: StartMenu,
    show_about: bool,
    about_minimized: bool,
    about_maximized: bool,
    about_prev_pos: Option<Point<Pixels>>,
    about_min_anim: f32,
    about_last_frame: Option<Instant>,
    about_pos: Point<Pixels>,
    dragging_offset: Option<Point<Pixels>>,
    about_view: Entity<AboutView>,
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
        let current_time = Self::format_now();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let updated = this.update(cx, |canvas, cx| {
                    canvas.current_time = Self::format_now();
                    cx.notify();
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();
        // Create AboutView and give it callbacks to close, minimize, and drag on DesktopCanvas
        let close_entity = cx.entity().clone();
        let min_entity = cx.entity().clone();
        let max_entity = cx.entity().clone();
        let drag_entity = cx.entity().clone();
        let about_view = cx.new(|_| {
            AboutView::new(
                // 2a. on_close
                move |_ev, _window, cx| {
                    close_entity.update(cx, |desktop, cx| {
                        desktop.show_about = false;
                        desktop.about_minimized = false;
                        desktop.about_maximized = false;
                        desktop.about_prev_pos = None;
                        desktop.about_min_anim = 1.0;
                        desktop.about_last_frame = None;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                // 2b. on_minimize (added)
                move |_ev, _window, cx| {
                    min_entity.update(cx, |desktop, cx| {
                        desktop.about_minimized = true;
                        desktop.dragging_offset = None;
                        cx.notify();
                    });
                },
                move |is_maximized, window, cx| {
                    let viewport = window.viewport_size();
                    let bar_height = Self::bar_height(window);
                    max_entity.update(cx, |desktop, cx| {
                        desktop.about_maximized = is_maximized;
                        desktop.dragging_offset = None;
                        if is_maximized {
                            desktop.about_prev_pos = Some(desktop.about_pos);
                            desktop.about_pos = point(px(0.0), bar_height);
                        } else if let Some(prev) = desktop.about_prev_pos.take() {
                            desktop.about_pos = prev;
                        } else {
                            let win_size = Self::about_normal_size(viewport);
                            desktop.about_pos = point(
                                (viewport.width - win_size.width) * 0.5,
                                ((viewport.height - win_size.height) * 0.5).max(bar_height),
                            );
                        }
                        cx.notify();
                    });
                },
                // 2d. on_drag_start
                move |ev, _window, cx| {
                    drag_entity.update(cx, |desktop, _cx| {
                        if !desktop.about_maximized {
                            desktop.dragging_offset = Some(point(
                                ev.position.x - desktop.about_pos.x,
                                ev.position.y - desktop.about_pos.y,
                            ));
                        }
                    });
                },
            )
        });

        Self {
            wallpaper,
            current_time,
            start_menu: StartMenu::new(),
            show_about: false,
            about_minimized: false, // 1. Initialized field
            about_maximized: false,
            about_prev_pos: None,
            about_min_anim: 1.0,
            about_last_frame: None,
            about_pos: point(px(300.0), px(200.0)),
            dragging_offset: None,
            about_view,
            dock: Dock::new(),
        }
    }
    fn center_about(&mut self, viewport: Size<Pixels>, bar_height: Pixels) {
        let about_size = AboutView::default_size(viewport);
        let center_x = ((viewport.width - about_size.width) / 2.0).max(px(0.0));
        let center_y = (((viewport.height - bar_height - about_size.height) / 2.0) + bar_height)
            .max(bar_height);
        self.about_pos = point(center_x, center_y);
    }

    fn format_now() -> String {
        Local::now().format("%a %b %d  %-I:%M %p").to_string()
    }

    fn bar_height(window: &Window) -> gpui::Pixels {
        (window.viewport_size().height * 0.022).clamp(px(26.0), px(40.0))
    }

    fn about_normal_size(viewport: Size<Pixels>) -> Size<Pixels> {
        size(
            (viewport.width * 0.45).clamp(px(520.0), px(960.0)),
            (viewport.height * 0.55).clamp(px(420.0), px(760.0)),
        )
    }

    fn render_menu_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar_height = Self::bar_height(window);
        let menu_open = self.start_menu.is_open;
        div()
            .w_full()
            .h(bar_height)
            .px(px(12.0))
            .bg(rgba(0x18181bcc))
            .border_b_1()
            .border_color(rgb(0x8f4a09))
            .flex()
            .items_center()
            .justify_between()
            .text_xs()
            .text_color(rgb(0xf4f4f5))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .text_size(px(17.0))
                    .child(
                        div()
                            .id("mbir-menu-btn")
                            .px(px(10.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .bg(if menu_open {
                                rgb(0x8f4a09)
                            } else {
                                rgba(0x00000000)
                            })
                            .hover(|s| s.bg(rgb(0x8f4a09)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.start_menu.toggle();
                                    cx.stop_propagation();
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
                    .child(self.current_time.clone()),
            )
    }

    fn menu_item(&self, label: &'static str) -> impl IntoElement {
        div()
            .px(px(8.0))
            .py(px(2.0))
            .rounded(px(4.0))
            .cursor_pointer()
            .hover(|style| style.bg(rgba(0xffffff1a)))
            .child(label)
    }
}
impl Render for DesktopCanvas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let bar_height = (viewport.height * 0.022).clamp(px(26.0), px(40.0));
        let about_size = AboutView::default_size(viewport);

        // Sync running state and collect open window bounds for dock intellihide
        self.dock.set_running(AppId::About, self.show_about);
        let mut open_window_rects = Vec::new();
        if self.show_about && !self.about_minimized {
            open_window_rects.push(Bounds {
                origin: self.about_pos,
                size: about_size,
            });
        }
        let target = if self.about_minimized { 1.0 } else { 0.0 };
        if (self.about_min_anim - target).abs() > 0.001 {
            let now = Instant::now();
            let dt = self
                .about_last_frame
                .map(|prev| now.duration_since(prev).as_secs_f32())
                .unwrap_or(0.016)
                .min(0.05);
            self.about_last_frame = Some(now);

            let speed = 1.0 / 0.22; // 220ms transition
            if target > self.about_min_anim {
                self.about_min_anim = (self.about_min_anim + dt * speed).min(1.0);
            } else {
                self.about_min_anim = (self.about_min_anim - dt * speed).max(0.0);
            }
            window.request_animation_frame();
        } else {
            self.about_min_anim = target;
            self.about_last_frame = None;
        }
        self.dock
            .update_animation(viewport, &open_window_rects, window);

        // Prepare the Start Menu deferred overlay (renders at priority 10 above all windows & dock)
        let start_menu_layer = self.start_menu.render(
            px(12.0), // Matches your old left(px(12.0)) alignment under "M-Bir"
            bar_height,
            viewport,
            cx,
            move |this, action, _window, cx| {
                match action {
                    StartMenuAction::OpenAbout => {
                        if !this.show_about {
                            this.center_about(viewport, bar_height);
                            this.about_min_anim = 1.0; // Animate in from dock
                            this.about_last_frame = None;
                        }
                        this.show_about = true;
                        this.about_minimized = false;
                    }
                    StartMenuAction::OpenBrowser => {
                        // Wire Browser window here when ready
                    }
                    StartMenuAction::OpenSettings => {
                        // Wire Settings window here when ready
                    }
                    StartMenuAction::QuitShell => {
                        cx.quit();
                    }
                }
                cx.notify();
            },
        );

        div()
            .relative()
            .size_full()
            .bg(rgb(0x121212))
            .on_mouse_move(
                cx.listener(move |this, ev: &gpui::MouseMoveEvent, _window, cx| {
                    if let Some(offset) = this.dragging_offset {
                        let new_x =
                            (ev.position.x - offset.x).clamp(px(0.0), viewport.width - px(80.0));
                        let new_y = (ev.position.y - offset.y)
                            .clamp(bar_height, viewport.height - px(32.0));
                        this.about_pos = point(new_x, new_y);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev, _window, _cx| {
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
            // 2. Main Desktop Layout (Menu bar + workspace area)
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
            // 3. About Window (renders below the dock when dock is revealed by edge hover)
            .when(self.show_about && self.about_min_anim < 0.999, |this| {
                // Smooth cubic ease-in-out
                let t = self.about_min_anim;
                let eased = if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                };

                // Shrink down to 10% size at bottom-center of the dock
                let scale = 1.0 - 0.9 * eased;
                let scaled_w = about_size.width * scale;
                let scaled_h = about_size.height * scale;

                let dock_target_x = viewport.width * 0.5 - scaled_w * 0.5;
                let dock_target_y = viewport.height - px(28.0) - scaled_h * 0.5;

                let cur_x = self.about_pos.x + (dock_target_x - self.about_pos.x) * eased;
                let cur_y = self.about_pos.y + (dock_target_y - self.about_pos.y) * eased;

                self.about_view.update(cx, |view, _| {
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
                                    this.about_minimized = false; // Restore from dock
                                } else {
                                    this.about_minimized = true; // Minimize if already visible
                                }
                            }
                            AppId::Browser => {}
                            AppId::Settings => {}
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
            // 5. Start Menu Overlay + Click-Outside Backdrop (priority 10 = always top window)
            .children(start_menu_layer)
    }
}
