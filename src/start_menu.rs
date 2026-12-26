use gpui::prelude::FluentBuilder;
use gpui::*;
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartMenuAction {
    OpenAbout,
    OpenBrowser,
    OpenSettings,
    ShutdownSystem,
    QuitShell,
}

pub trait StartMenuHost: Sized + 'static {
    fn close_start_menu(&mut self, cx: &mut Context<Self>);
    fn set_start_menu_category(&mut self, index: usize, cx: &mut Context<Self>);
}

pub struct StartMenu {
    pub is_open: bool,
    pub selected_category: usize,
}

impl StartMenu {
    pub fn new() -> Self {
        Self {
            is_open: false,
            selected_category: 0,
        }
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    /// Triggers a clean Windows system shutdown when requested.
    pub fn trigger_system_shutdown() {
        #[cfg(target_os = "windows")]
        {
            let _ = Command::new("shutdown").args(["/s", "/t", "0"]).spawn();
        }
    }

    pub fn render<T: StartMenuHost>(
        &self,
        _anchor_x: Pixels,
        bar_height: Pixels,
        viewport: Size<Pixels>,
        cx: &mut Context<T>,
        on_action: impl Fn(&mut T, StartMenuAction, &mut Window, &mut App) + Clone + 'static,
    ) -> Option<AnyElement> {
        if !self.is_open {
            return None;
        }

        let res_scale = (viewport.height / px(1080.0)).clamp(0.85, 1.5);
        let panel_width = (viewport.width * 0.20).clamp(px(260.0), px(520.0)); // 1/5 of screen width
        let panel_height = (viewport.height - bar_height).max(px(200.0));

        // Matches your MasterWindow / AboutView dark palette
        let panel_bg = rgb(0x1d1f24);
        let surface_bg = rgb(0x262930);
        let selected_bg = rgb(0x363b45);
        let border_color = rgb(0x2e323b);
        let text_white = rgb(0xffffff);

        let categories = ["Applications", "System"];
        let selected_cat = self.selected_category;

        let items: &[(&str, StartMenuAction)] = match selected_cat {
            0 => &[
                ("Browser", StartMenuAction::OpenBrowser),
                ("About M-Bir", StartMenuAction::OpenAbout),
            ],
            _ => &[
                ("System Settings", StartMenuAction::OpenSettings),
                ("About M-Bir", StartMenuAction::OpenAbout),
            ],
        };

        let on_action_items = on_action.clone();
        let on_action_shutdown = on_action.clone();
        let on_action_quit = on_action;

        let overlay = div()
            .id("start-menu-overlay")
            .absolute()
            .top(bar_height)
            .left_0()
            .right_0()
            .bottom_0()
            .size_full()
            // Click anywhere outside the left panel to close
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|host, _ev, _window, cx| {
                    host.close_start_menu(cx);
                }),
            )
            // Full-Height Left Panel (1/5 screen width)
            .child(
                div()
                    .id("start-menu-panel")
                    .absolute()
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(panel_width)
                    .h(panel_height)
                    .bg(panel_bg)
                    .border_r_2()
                    .border_color(border_color)
                    .shadow_lg()
                    .p(px(16.0) * res_scale)
                    .flex()
                    .flex_col()
                    .justify_between()
                    .text_color(text_white)
                    // Prevent clicks inside the panel from closing it via backdrop
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    // TOP SECTION: Header, Category Pills & App List
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(14.0) * res_scale)
                            // Brand Header
                            .child(
                                div()
                                    .pb(px(10.0) * res_scale)
                                    .border_b_1()
                                    .border_color(border_color)
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(20.0) * res_scale)
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(text_white)
                                            .child("M-Bir"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0) * res_scale)
                                            .text_color(rgb(0xa1a7b3))
                                            .child("v0.0.3"),
                                    ),
                            )
                            // Category Selector Row
                            .child(div().flex().flex_row().gap(px(6.0) * res_scale).children(
                                categories.iter().enumerate().map(|(idx, label)| {
                                    let active = idx == selected_cat;
                                    div()
                                        .id(("start-cat", idx))
                                        .flex_1()
                                        .py(px(7.0) * res_scale)
                                        .px(px(10.0) * res_scale)
                                        .rounded(px(6.0) * res_scale)
                                        .text_center()
                                        .text_size(px(13.5) * res_scale)
                                        .text_color(text_white)
                                        .cursor_pointer()
                                        .when(active, |d| {
                                            d.bg(selected_bg).font_weight(FontWeight::SEMIBOLD)
                                        })
                                        .when(!active, |d| {
                                            d.bg(surface_bg).hover(|st| st.bg(selected_bg))
                                        })
                                        .on_click(cx.listener(move |host, _ev, _win, cx| {
                                            host.set_start_menu_category(idx, cx);
                                        }))
                                        .child(*label)
                                }),
                            ))
                            // Launchable App / System Items
                            .child(div().flex().flex_col().gap(px(6.0) * res_scale).children(
                                items.iter().enumerate().map(|(idx, (label, act))| {
                                    let action = *act;
                                    let cb = on_action_items.clone();
                                    div()
                                        .id(("start-item", idx))
                                        .w_full()
                                        .px(px(12.0) * res_scale)
                                        .py(px(10.0) * res_scale)
                                        .rounded(px(6.0) * res_scale)
                                        .bg(surface_bg)
                                        .hover(|st| st.bg(selected_bg))
                                        .cursor_pointer()
                                        .text_size(px(15.0) * res_scale)
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(text_white)
                                        .on_click(cx.listener(move |host, _ev, win, cx| {
                                            host.close_start_menu(cx);
                                            cb(host, action, win, cx);
                                        }))
                                        .child(*label)
                                }),
                            )),
                    )
                    // BOTTOM SECTION: Two Large Power/Session Buttons
                    .child(
                        div()
                            .pt(px(12.0) * res_scale)
                            .border_t_1()
                            .border_color(border_color)
                            .flex()
                            .flex_row()
                            .gap(px(10.0) * res_scale)
                            // 1. Shutdown System Button
                            .child(
                                div()
                                    .id("start-shutdown-btn")
                                    .flex_1()
                                    .py(px(14.0) * res_scale)
                                    .px(px(10.0) * res_scale)
                                    .rounded(px(8.0) * res_scale)
                                    .bg(surface_bg)
                                    .border_1()
                                    .border_color(border_color)
                                    .hover(|st| st.bg(rgb(0xa84a4a))) // Matte terracotta hover
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(14.5) * res_scale)
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(text_white)
                                    .on_click(cx.listener(move |host, _ev, win, cx| {
                                        host.close_start_menu(cx);
                                        on_action_shutdown(
                                            host,
                                            StartMenuAction::ShutdownSystem,
                                            win,
                                            cx,
                                        );
                                    }))
                                    .child("Shutdown System"),
                            )
                            // 2. Quit Mbir Button
                            .child(
                                div()
                                    .id("start-quit-btn")
                                    .flex_1()
                                    .py(px(14.0) * res_scale)
                                    .px(px(10.0) * res_scale)
                                    .rounded(px(8.0) * res_scale)
                                    .bg(surface_bg)
                                    .border_1()
                                    .border_color(border_color)
                                    .hover(|st| st.bg(rgb(0x9c7a3c))) // Matte ochre hover
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(16.0) * res_scale)
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(text_white)
                                    .on_click(cx.listener(move |host, _ev, win, cx| {
                                        host.close_start_menu(cx);
                                        on_action_quit(host, StartMenuAction::QuitShell, win, cx);
                                    }))
                                    .child("Quit Mbir"),
                            ),
                    ),
            )
            .into_any_element();
        Some(deferred(overlay).with_priority(10).into_any_element())
    }
}
