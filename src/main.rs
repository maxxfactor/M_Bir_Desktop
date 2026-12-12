use gpui::{
    App, Context, ObjectFit, QuitMode, Render, Window, WindowBounds, WindowDecorations,
    WindowOptions, actions, div, img, prelude::*, rgb,
};
use std::path::PathBuf;

actions!(shell, [QuitShell]);

struct DesktopCanvas {
    wallpaper: PathBuf,
}

impl Render for DesktopCanvas {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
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
                    .justify_between(),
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
                    cx.new(|_| DesktopCanvas {
                        wallpaper: PathBuf::from("images/bg-2560x1440.jpg"),
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
