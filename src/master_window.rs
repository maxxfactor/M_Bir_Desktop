use gpui::prelude::FluentBuilder;
use gpui::*;

#[derive(IntoElement)]
pub struct MasterWindow {
    title: SharedString,
    width: Pixels,
    height: Pixels,
    scale: f32,
    content: AnyElement,
    on_close: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    on_minimize: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    on_drag_start: Option<Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>>,
}

impl MasterWindow {
    pub fn new(title: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self {
            title: title.into(),
            width: px(400.0),
            height: px(300.0),
            scale: 1.0,
            content: content.into_any_element(),
            on_close: None,
            on_minimize: None,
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

    pub fn on_drag_start(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_drag_start = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for MasterWindow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let s = self.scale;
        div()
            .flex()
            .flex_col()
            .w(self.width * s)
            .h(self.height * s)
            .bg(rgba(0x18181bd1))
            .border_1()
            .border_color(rgb(0x8f4a09))
            .rounded_md()
            .shadow_lg()
            .overflow_hidden()
            // Custom Title Bar
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(32.0) * s)
                    .px(px(12.0) * s)
                    .bg(rgba(0x242429e0))
                    .border_b_1()
                    .border_color(rgb(0x8f4a09))
                    .cursor_grab()
                    .when_some(self.on_drag_start, |this, handler| {
                        this.on_mouse_down(MouseButton::Left, move |ev, win, cx| {
                            handler(ev, win, cx);
                        })
                    })
                    // Left-side Window Controls Container
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0) * s)
                            .w(px(56.0) * s)
                            .text_size(px(13.0) * s)
                            // Close Button (far left)
                            .child(
                                div()
                                    .id("close-btn")
                                    .px(px(8.0) * s)
                                    .py(px(2.0) * s)
                                    .rounded_sm()
                                    .text_color(rgb(0xcccccc))
                                    .hover(|st| st.bg(rgb(0xc42b1c)).text_color(rgb(0xffffff)))
                                    .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation();
                                    })
                                    .when_some(self.on_close, |this, handler| {
                                        this.on_click(move |ev, win, cx| handler(ev, win, cx))
                                    })
                                    .child("✕"),
                            )
                            // Minimize Button (next to close)
                            .child(
                                div()
                                    .id("minimize-btn")
                                    .px(px(8.0) * s)
                                    .py(px(2.0) * s)
                                    .rounded_sm()
                                    .text_color(rgb(0xcccccc))
                                    .hover(|st| st.bg(rgb(0x8f4a09)).text_color(rgb(0xffffff)))
                                    .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation();
                                    })
                                    .when_some(self.on_minimize, |this, handler| {
                                        this.on_click(move |ev, win, cx| handler(ev, win, cx))
                                    })
                                    .child("−"),
                            ),
                    )
                    // Window Title (to the right of controls)
                    .child(
                        div()
                            .text_size(px(14.0) * s)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xffffff))
                            .child(self.title),
                    )
                    .child(div().w(px(56.0) * s)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .text_center()
                    .p(px(16.0) * s)
                    .text_color(rgb(0xeeeeee))
                    .child(self.content),
            )
    }
}
