use crate::master_window::MasterWindow;
use gpui::*;

pub struct AboutView {
    pub scale: f32,
    pub sidebar_open: bool,
    pub maximized: bool,
    on_close: Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
    on_minimize: Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
    on_maximize: Box<dyn Fn(bool, &mut Window, &mut App) + 'static>,
    on_drag_start: Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>,
}

impl AboutView {
    pub fn new(
        on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_minimize: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_maximize: impl Fn(bool, &mut Window, &mut App) + 'static,
        on_drag_start: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            scale: 1.0,
            sidebar_open: true,
            maximized: false,
            on_close: Box::new(on_close),
            on_minimize: Box::new(on_minimize),
            on_maximize: Box::new(on_maximize),
            on_drag_start: Box::new(on_drag_start),
        }
    }
}

impl Render for AboutView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let bar_height = (viewport.height * 0.022).clamp(px(26.0), px(40.0));

        let (width, height) = if self.maximized {
            (viewport.width, viewport.height - bar_height)
        } else {
            (
                (viewport.width * 0.45).clamp(px(520.0), px(960.0)),
                (viewport.height * 0.55).clamp(px(420.0), px(760.0)),
            )
        };
        // Combine resolution multiplier with the window's open/minimize animation scale
        let res_scale = (viewport.height / px(1080.0)).clamp(0.85, 1.5);
        let s = self.scale * res_scale;

        let sidebar = div()
            .flex()
            .flex_col()
            .gap(px(4.0) * s)
            .text_size(px(14.0) * s)
            .child(
                div()
                    .px(px(10.0) * s)
                    .py(px(6.0) * s)
                    .rounded_sm()
                    .bg(rgba(0x00000033))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Overview"),
            )
            .child(
                div()
                    .px(px(10.0) * s)
                    .py(px(6.0) * s)
                    .rounded_sm()
                    .hover(|st| st.bg(rgba(0x00000022)))
                    .cursor_pointer()
                    .child("Credits"),
            );

        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .w_full()
            .items_center()
            .justify_between()
            .py(px(16.0) * s)
            // Top spacer to keep balance with the bottom footer
            .child(div().h(px(12.0) * s))
            // Center hero info
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(10.0) * s)
                    .child(
                        div()
                            .text_size(px(26.0) * s)
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child("M-Bir Desktop Shell"),
                    )
                    .child(
                        div()
                            .text_size(px(16.0) * s)
                            .text_color(rgb(0xd4d4d8))
                            .child("Version 0.1.0"),
                    ),
            )
            // Bottom footer anchored cleanly at the base of the flex container
            .child(
                div()
                    .text_size(px(13.0) * s)
                    .text_color(rgb(0xaaaaaa))
                    .child("Built with Rust & GPUI"),
            );

        MasterWindow::new(body)
            .size(width, height)
            .scale(self.scale)
            .sidebar(self.sidebar_open, sidebar)
            .sidebar_width(px(190.0) * res_scale)
            .on_toggle_sidebar(cx.listener(|this, _, _, cx| {
                this.sidebar_open = !this.sidebar_open;
                cx.notify();
            }))
            .on_close(cx.listener(|this, ev, window, cx| {
                (this.on_close)(ev, window, cx);
            }))
            .on_minimize(cx.listener(|this, ev, window, cx| {
                (this.on_minimize)(ev, window, cx);
            }))
            .on_maximize(cx.listener(|this, _, window, cx| {
                this.maximized = !this.maximized;
                (this.on_maximize)(this.maximized, window, cx);
                cx.notify();
            }))
            .on_drag_start(cx.listener(|this, ev, window, cx| {
                (this.on_drag_start)(ev, window, cx);
            }))
    }
}
