use gpui::prelude::FluentBuilder;
use gpui::*;

#[derive(IntoElement)]
pub struct MasterWindow {
    id: ElementId,
    width: Pixels,
    height: Pixels,
    scale: f32,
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
            scale: 1.0,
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
        // Scales controls up on 1440p/4K displays while keeping a comfortable baseline at 1080p
        let res_scale = (viewport.height / px(1080.0)).clamp(1.0, 1.5);
        let ui_s = s * res_scale;

        let frame_color = rgb(0x8f4a09);
        let content_bg = rgba(0x18181bd1);
        let border_thickness = px(4.0) * s;

        // Explicit comfortable button hit targets (~26x22px at 1080p, ~35x30px at 1440p)
        let btn_w = px(26.0) * ui_s;
        let btn_h = px(22.0) * ui_s;
        let btn_text = px(14.0) * ui_s;
        let top_clearance = px(36.0) * ui_s;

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

                let speed = 1.0 / 0.18; // 180ms transition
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
            // Cubic ease-out
            1.0 - (1.0 - state.anim).powi(3)
        });

        div()
            .relative()
            .flex()
            .flex_row()
            .w(self.width * s)
            .h(self.height * s)
            .bg(frame_color)
            .p(border_thickness)
            .rounded_md()
            .shadow_lg()
            .overflow_hidden()
            // 1. Hidable Left Sidebar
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
                                .pt(top_clearance)
                                .px(px(10.0) * self.scale)
                                .pb(px(10.0) * self.scale)
                                .opacity(eased)
                                .child(sidebar_content),
                        ),
                )
            })
            // 2. Main Content View
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .h_full()
                    .bg(content_bg)
                    .rounded(px(4.0) * s)
                    .when(!self.sidebar_open, |main| main.pt(top_clearance))
                    .items_center()
                    .justify_center()
                    .text_center()
                    .p(px(16.0) * s)
                    .text_color(rgb(0xeeeeee))
                    .overflow_hidden()
                    .child(self.content),
            )
            // 3. Invisible Top Drag Sensor (tall enough to match the larger controls)
            .child(
                div()
                    .id("top-drag-sensor")
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(28.0) * ui_s)
                    .cursor_grab()
                    .when_some(self.on_drag_start, |this, handler| {
                        this.on_mouse_down(MouseButton::Left, move |ev, win, cx| {
                            handler(ev, win, cx);
                        })
                    }),
            )
            // 4. Upper-Left Window Controls
            .child(
                div()
                    .absolute()
                    .top(px(6.0) * ui_s)
                    .left(px(8.0) * ui_s)
                    .flex()
                    .items_center()
                    .gap(px(5.0) * ui_s)
                    .text_size(btn_text)
                    // Close Button
                    .child(
                        div()
                            .id("close-btn")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(btn_w)
                            .h(btn_h)
                            .rounded_sm()
                            .text_color(rgb(0xeeeeee))
                            .hover(|st| st.bg(rgb(0xc42b1c)).text_color(rgb(0xffffff)))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .when_some(self.on_close, |this, handler| {
                                this.on_click(move |ev, win, cx| handler(ev, win, cx))
                            })
                            .child("✕"),
                    )
                    // Minimize Button
                    .child(
                        div()
                            .id("minimize-btn")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(btn_w)
                            .h(btn_h)
                            .rounded_sm()
                            .text_color(rgb(0xeeeeee))
                            .hover(|st| st.bg(rgba(0x00000044)).text_color(rgb(0xffffff)))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .when_some(self.on_minimize, |this, handler| {
                                this.on_click(move |ev, win, cx| handler(ev, win, cx))
                            })
                            .child("−"),
                    )
                    // Maximize Button
                    .child(
                        div()
                            .id("maximize-btn")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(btn_w)
                            .h(btn_h)
                            .rounded_sm()
                            .text_color(rgb(0xeeeeee))
                            .hover(|st| st.bg(rgba(0x00000044)).text_color(rgb(0xffffff)))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .when_some(self.on_maximize, |this, handler| {
                                this.on_click(move |ev, win, cx| handler(ev, win, cx))
                            })
                            .child("+"),
                    )
                    // Sidebar Toggle Button
                    .child(
                        div()
                            .id("sidebar-toggle-btn")
                            .ml(px(4.0) * ui_s)
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(btn_w)
                            .h(btn_h)
                            .rounded_sm()
                            .hover(|st| st.bg(rgba(0x00000044)))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .when_some(self.on_toggle_sidebar, |this, handler| {
                                this.on_click(move |ev, win, cx| handler(ev, win, cx))
                            })
                            // Crisp vector sidebar icon
                            .child(
                                div()
                                    .w(px(14.0) * ui_s)
                                    .h(px(11.0) * ui_s)
                                    .border_1()
                                    .border_color(rgb(0xeeeeee))
                                    .rounded(px(2.0) * ui_s)
                                    .flex()
                                    .flex_row()
                                    .child(div().w(px(4.0) * ui_s).h_full().bg(rgb(0xeeeeee))),
                            ),
                    ),
            )
    }
}
