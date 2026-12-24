use gpui::prelude::FluentBuilder;
use gpui::*;

#[derive(IntoElement)]
pub struct MasterWindow {
    id: ElementId,
    width: Pixels,
    height: Pixels,
    origin: Point<Pixels>,
    scale: f32,
    maximized: bool,
    sidebar_open: bool,
    sidebar_width: Pixels,
    sidebar_content: Option<AnyElement>,
    content: AnyElement,
    on_close: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    on_minimize: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    on_maximize: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    on_toggle_sidebar: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    on_drag_start: Option<Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>>,
}

impl MasterWindow {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            id: ElementId::Name("master-window".into()),
            width: px(400.0),
            height: px(300.0),
            origin: Point::default(),
            scale: 1.0,
            maximized: false,
            sidebar_open: true,
            sidebar_width: px(190.0),
            sidebar_content: None,
            content: content.into_any_element(),
            on_close: None,
            on_minimize: None,
            on_maximize: None,
            on_toggle_sidebar: None,
            on_drag_start: None,
        }
    }

    pub fn origin(mut self, origin: Point<Pixels>) -> Self {
        self.origin = origin;
        self
    }

    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    pub fn size(mut self, width: Pixels, height: Pixels) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale.clamp(0.05, 1.0);
        self
    }

    pub fn sidebar(mut self, open: bool, content: impl IntoElement) -> Self {
        self.sidebar_open = open;
        self.sidebar_content = Some(content.into_any_element());
        self
    }

    pub fn sidebar_width(mut self, width: Pixels) -> Self {
        self.sidebar_width = width;
        self
    }

    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Box::new(handler));
        self
    }

    pub fn on_minimize(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_minimize = Some(Box::new(handler));
        self
    }

    pub fn on_maximize(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_maximize = Some(Box::new(handler));
        self
    }

    pub fn on_toggle_sidebar(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_sidebar = Some(Box::new(handler));
        self
    }

    pub fn on_drag_start(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_drag_start = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for MasterWindow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = self.scale;
        let viewport = window.viewport_size();
        let res_scale = (viewport.height / px(1080.0)).clamp(1.0, 1.5);

        // Dark mode layered palette
        let rail_bg = rgb(0x262930); // Lighter vertical left rail
        let sidebar_and_frame_bg = rgb(0x1d1f24); // Mid slate for sidebar & outer frame
        let content_bg = rgb(0x141518); // Deepest charcoal for content area
        let border_color = rgb(0x2e323b); // Subtle rim & divider highlight
        let text_white = rgb(0xffffff);

        #[derive(Clone)]
        struct SidebarAnimState {
            anim: f32,
            last_frame: Option<std::time::Instant>,
        }

        let anim_state = window.use_keyed_state((self.id.clone(), "sidebar-anim"), cx, |_, _| {
            SidebarAnimState {
                anim: if self.sidebar_open { 1.0 } else { 0.0 },
                last_frame: None,
            }
        });

        #[derive(Clone)]
        struct CloseAnimState {
            closing: bool,
            anim: f32,
            last_frame: Option<std::time::Instant>,
        }

        let close_state =
            window.use_keyed_state((self.id.clone(), "close-anim"), cx, |_, _| CloseAnimState {
                closing: false,
                anim: 0.0,
                last_frame: None,
            });

        let rail_press_pos =
            window.use_keyed_state((self.id.clone(), "rail-press-pos"), cx, |_, _| {
                None::<Point<Pixels>>
            });

        let eased = anim_state.update(cx, |state, _| {
            let target = if self.sidebar_open { 1.0 } else { 0.0 };
            if (state.anim - target).abs() > 0.001 {
                let now = std::time::Instant::now();
                let dt = state
                    .last_frame
                    .map(|prev| now.duration_since(prev).as_secs_f32())
                    .unwrap_or(0.016)
                    .min(0.05);
                state.last_frame = Some(now);

                let speed = 1.0 / 0.18;
                if target > state.anim {
                    state.anim = (state.anim + dt * speed).min(1.0);
                } else {
                    state.anim = (state.anim - dt * speed).max(0.0);
                }
                window.request_animation_frame();
            } else {
                state.anim = target;
                state.last_frame = None;
            }
            1.0 - (1.0 - state.anim).powi(3)
        });

        #[derive(Clone)]
        struct MaxAnimState {
            anim: f32,
            last_frame: Option<std::time::Instant>,
        }

        let max_state =
            window.use_keyed_state((self.id.clone(), "max-anim"), cx, |_, _| MaxAnimState {
                anim: if self.maximized { 1.0 } else { 0.0 },
                last_frame: None,
            });

        let max_eased = max_state.update(cx, |state, _| {
            let target = if self.maximized { 1.0 } else { 0.0 };
            if (state.anim - target).abs() > 0.001 {
                let now = std::time::Instant::now();
                let dt = state
                    .last_frame
                    .map(|prev| now.duration_since(prev).as_secs_f32())
                    .unwrap_or(0.016)
                    .min(0.05);
                state.last_frame = Some(now);

                let speed = 1.0 / 0.22; // 220ms smooth grow / shrink
                if target > state.anim {
                    state.anim = (state.anim + dt * speed).min(1.0);
                } else {
                    state.anim = (state.anim - dt * speed).max(0.0);
                }
                window.request_animation_frame();
            } else {
                state.anim = target;
                state.last_frame = None;
            }
            // Cubic ease-in-out
            let t = state.anim;
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
            }
        });

        let on_close = self.on_close;
        let close_eased = close_state.update(cx, |state, cx| {
            if state.closing {
                if state.anim < 0.999 {
                    let now = std::time::Instant::now();
                    let dt = state
                        .last_frame
                        .map(|prev| now.duration_since(prev).as_secs_f32())
                        .unwrap_or(0.016)
                        .min(0.05);
                    state.last_frame = Some(now);

                    let speed = 1.0 / 0.16;
                    state.anim = (state.anim + dt * speed).min(1.0);
                    window.request_animation_frame();
                } else {
                    state.closing = false;
                    state.anim = 0.0;
                    state.last_frame = None;
                    if let Some(ref handler) = on_close {
                        handler(&ClickEvent::default(), window, cx);
                    }
                    return 1.0;
                }
            }
            state.anim.powi(3)
        });

        let bar_height = (viewport.height * 0.022).clamp(px(26.0), px(40.0));
        let target_bounds = Bounds {
            origin: point(px(0.0), bar_height),
            size: size(viewport.width, viewport.height - bar_height),
        };

        // Interpolated window size & position between floating and maximized
        let cur_w = self.width + (target_bounds.size.width - self.width) * max_eased;
        let cur_h = self.height + (target_bounds.size.height - self.height) * max_eased;
        let cur_x = self.origin.x + (target_bounds.origin.x - self.origin.x) * max_eased;
        let cur_y = self.origin.y + (target_bounds.origin.y - self.origin.y) * max_eased;

        let max_offset_x = (cur_x - self.origin.x) * s;
        let max_offset_y = (cur_y - self.origin.y) * s;

        // Combine with close-implode animation
        let close_scale = (1.0 - close_eased).max(0.001);
        let eff_s = s * close_scale;
        let shrink_offset_x = cur_w * s * (1.0 - close_scale) * 0.5;
        let shrink_offset_y = cur_h * s * (1.0 - close_scale) * 0.5;

        let ui_s = eff_s * res_scale;
        let border_thickness = px(6.0) * eff_s;
        let btn_size = px(22.0) * ui_s;
        let btn_text = px(13.0) * ui_s;
        let rail_width = btn_size + px(14.0) * ui_s;

        // Smoothly flatten corners to 0px when maximized
        let corner_factor = 1.0 - max_eased;
        let outer_radius = px(14.0) * eff_s * corner_factor;
        let inner_rail_radius = (outer_radius - px(2.0)).max(px(0.0));
        let content_radius = px(8.0) * eff_s * corner_factor;

        let press_pos_down = rail_press_pos.clone();
        let press_pos_click = rail_press_pos.clone();
        let close_state_btn = close_state.clone();
        let on_drag_start = self.on_drag_start;
        let on_toggle_sidebar = self.on_toggle_sidebar;

        div()
            .relative()
            .flex()
            .flex_row()
            .ml(max_offset_x + shrink_offset_x)
            .mt(max_offset_y + shrink_offset_y)
            .w(cur_w * eff_s)
            .h(cur_h * eff_s)
            .opacity(1.0 - close_eased)
            .bg(sidebar_and_frame_bg)
            .border_2()
            .border_color(border_color)
            .rounded(outer_radius)
            .when(!self.maximized, |d| d.border_2().border_color(border_color))
            .shadow_lg()
            .overflow_hidden()
            // 1. Full-Height Lighter Left Vertical Rail
            .child(
                div()
                    .id("left-window-rail")
                    .relative()
                    .w(rail_width)
                    .h_full()
                    .flex_shrink_0()
                    .bg(rail_bg)
                    .rounded_tl(inner_rail_radius)
                    .rounded_bl(inner_rail_radius)
                    .border_r_1()
                    .border_color(border_color)
                    .flex()
                    .flex_col()
                    .items_center()
                    .py(px(10.0) * ui_s)
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |ev, win, cx| {
                        press_pos_down.write(cx, Some(ev.position));
                        if let Some(ref handler) = on_drag_start {
                            handler(ev, win, cx);
                        }
                    })
                    .on_click(move |ev, win, cx| {
                        let was_click = press_pos_click
                            .read(cx)
                            .map(|start| {
                                (ev.position().x - start.x).abs() < px(4.0)
                                    && (ev.position().y - start.y).abs() < px(4.0)
                            })
                            .unwrap_or(true);
                        press_pos_click.write(cx, None);

                        if was_click {
                            if let Some(ref handler) = on_toggle_sidebar {
                                handler(ev, win, cx);
                            }
                        }
                    })
                    // Top: Circular Close, Minimize, and Maximize Buttons
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(6.0) * ui_s)
                            .text_size(btn_text)
                            .child(
                                div()
                                    .id("close-btn")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(btn_size)
                                    .h(btn_size)
                                    .rounded_full()
                                    .text_color(text_white)
                                    .hover(|st| st.bg(rgb(0xa84a4a)).text_color(text_white))
                                    .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .on_click(move |_ev, win, cx| {
                                        cx.stop_propagation();
                                        close_state_btn.update(cx, |state, _| {
                                            if !state.closing {
                                                state.closing = true;
                                                state.anim = 0.0;
                                                state.last_frame = None;
                                                win.refresh();
                                            }
                                        });
                                    })
                                    .child("✕"),
                            )
                            .child(
                                div()
                                    .id("minimize-btn")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(btn_size)
                                    .h(btn_size)
                                    .rounded_full()
                                    .text_color(text_white)
                                    .hover(|st| st.bg(rgb(0x9c7a3c)).text_color(text_white))
                                    .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .when_some(self.on_minimize, |this, handler| {
                                        this.on_click(move |ev, win, cx| {
                                            cx.stop_propagation();
                                            handler(ev, win, cx);
                                        })
                                    })
                                    .child("−"),
                            )
                            .child(
                                div()
                                    .id("maximize-btn")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(btn_size)
                                    .h(btn_size)
                                    .rounded_full()
                                    .text_color(text_white)
                                    .hover(|st| st.bg(rgb(0x4a825b)).text_color(text_white))
                                    .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .when_some(self.on_maximize, |this, handler| {
                                        this.on_click(move |ev, win, cx| {
                                            cx.stop_propagation();
                                            handler(ev, win, cx);
                                        })
                                    })
                                    .child("+"),
                            ),
                    )
                    // Middle: Centered Sidebar Logo
                    .child(
                        div()
                            .my_auto()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .w(px(15.0) * ui_s)
                                    .h(px(12.0) * ui_s)
                                    .border_1()
                                    .border_color(text_white)
                                    .rounded(px(2.0) * ui_s)
                                    .flex()
                                    .flex_row()
                                    .child(div().w(px(4.0) * ui_s).h_full().bg(text_white)),
                            ),
                    )
                    // Bottom spacer so the sidebar logo stays dead-center vertically
                    .child(div().h(btn_size * 3.0 + px(12.0) * ui_s)),
            )
            // 2. Right Workspace (Sidebar + Framed Content Area)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .h_full()
                    .p(border_thickness)
                    .overflow_hidden()
                    .when_some(self.sidebar_content, |this, sidebar_content| {
                        if eased <= 0.001 {
                            return this;
                        }
                        this.child(
                            div()
                                .w(self.sidebar_width * eased)
                                .h_full()
                                .overflow_hidden()
                                .flex_shrink_0()
                                .child(
                                    div()
                                        .w(self.sidebar_width)
                                        .h_full()
                                        .flex()
                                        .flex_col()
                                        .pt(px(8.0) * ui_s)
                                        .pr(px(10.0) * self.scale)
                                        .pl(px(4.0) * self.scale)
                                        .pb(px(8.0) * self.scale)
                                        .text_color(text_white)
                                        .opacity(eased)
                                        .child(sidebar_content),
                                ),
                        )
                    })
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .h_full()
                            .bg(content_bg)
                            .rounded(content_radius)
                            .items_center()
                            .justify_center()
                            .text_center()
                            .p(px(16.0) * s)
                            .text_color(text_white)
                            .overflow_hidden()
                            .child(self.content),
                    ),
            )
    }
}
