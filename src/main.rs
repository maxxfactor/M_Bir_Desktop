mod about;
mod desktop;
mod dock;
mod master_window;
mod msettings;
mod mweb;
mod start_menu;

use desktop::DesktopCanvas;
use gpui::{App, QuitMode, WindowBounds, WindowDecorations, WindowOptions, actions, prelude::*};
use std::path::PathBuf;

actions!(shell, [QuitShell]);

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
