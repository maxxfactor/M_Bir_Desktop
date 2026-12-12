use chrono::Local;
use gpui::{
    App, Context, ObjectFit, QuitMode, Render, Window, WindowBounds, WindowDecorations,
    WindowOptions, actions, div, img, prelude::*, px, rgb, rgba,
};
use std::{path::PathBuf, time::Duration};

actions!(shell, [QuitShell]);

struct DesktopCanvas {
    wallpaper: PathBuf,
    current_time: String,
}

impl DesktopCanvas {
    fn new(wallpaper: PathBuf, cx: &mut Context<Self>) -> Self {
        let current_time = Self::format_now();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let updated = this.update(cx, |canvas, cx| {
                    canvas.current_time = Self::format_now();
                    cx.notify(); // Tells GPUI to re-render DesktopCanvas
                });
                if updated.is_err() {
                    break; // Stop the loop if DesktopCanvas is dropped
                }
            }
        })
        .detach();
        Self {
            wallpaper,
            current_time,
        }
    }
    fn format_now() -> String {
        // e.g., "Sat Dec 12  1:18 AM" (use "%a %b %d  %I:%M:%S %p" to include seconds)
        Local::now().format("%a %b %d  %I:%M %p").to_string()
    }
    fn render_menu_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar_height = (window.viewport_size().height * 0.022).clamp(px(26.0), px(40.0));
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
                    .child(div().font_weight(gpui::FontWeight::BOLD).child("M-Bir"))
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
                    .text_size(px(17.0))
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
        div()
            .relative()
            .size_full()
            .bg(rgb(0x121212))
            .child(
                img(self.wallpaper.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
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
    }
}
fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let area = cx.primary_display().map(|d| d.bounds()).unwrap_or_default();
            cx.bind_keys([gpui::KeyBinding::new("escape", QuitShell, None)]);
            cx.on_action(|_: &QuitShell, cx| cx.quit());
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Fullscreen(area)),
                    titlebar: None,
                    window_decorations: Some(WindowDecorations::Client),
                    is_movable: false,
                    is_resizable: false,
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|cx| DesktopCanvas::new(PathBuf::from("images/bg-2560x1440.jpg"), cx))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
