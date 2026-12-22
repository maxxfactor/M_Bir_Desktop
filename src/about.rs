use crate::master_window::MasterWindow;
use gpui::*;

pub struct AboutView {
    pub scale: f32,
    on_close: Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
    on_minimize: Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
    on_drag_start: Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>,
}

impl AboutView {
    pub fn new(
        on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_minimize: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_drag_start: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            scale: 1.0,
            on_close: Box::new(on_close),
            on_minimize: Box::new(on_minimize),
            on_drag_start: Box::new(on_drag_start),
        }
    }
}

impl Render for AboutView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.scale;
        let body = div()
            .flex()
            .flex_col()
            .gap(px(8.0) * s)
            .child(
                div()
                    .text_size(px(18.0) * s)
                    .font_weight(FontWeight::BOLD)
                    .child("M-Bir Desktop Shell"),
            )
            .child(div().text_size(px(14.0) * s).child("Version 0.1.0"))
            .child(
                div()
                    .text_size(px(12.0) * s)
                    .text_color(rgb(0xaaaaaa))
                    .child("Built with Rust & GPUI"),
            );

        MasterWindow::new("About M-Bir", body)
            .size(px(420.0), px(320.0))
            .scale(s)
            .on_close(cx.listener(|this, ev, window, cx| {
                (this.on_close)(ev, window, cx);
            }))
            .on_minimize(cx.listener(|this, ev, window, cx| {
                (this.on_minimize)(ev, window, cx);
            }))
            .on_drag_start(cx.listener(|this, ev, window, cx| {
                (this.on_drag_start)(ev, window, cx);
            }))
    }
}
