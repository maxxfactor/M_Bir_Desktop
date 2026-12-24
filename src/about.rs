use crate::master_window::MasterWindow;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AboutTab {
    AboutMbir,
    Changelog,
}

pub struct AboutView {
    pub scale: f32,
    pub sidebar_open: bool,
    pub maximized: bool,
    pub origin: Point<Pixels>,
    pub active_tab: AboutTab,
    pub prev_tab: AboutTab,
    pub tab_anim: f32,
    pub tab_last_frame: Option<Instant>,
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
            origin: Point::default(),
            scale: 1.0,
            sidebar_open: true,
            maximized: false,
            active_tab: AboutTab::AboutMbir,
            prev_tab: AboutTab::AboutMbir,
            tab_anim: 1.0,
            tab_last_frame: None,
            on_close: Box::new(on_close),
            on_minimize: Box::new(on_minimize),
            on_maximize: Box::new(on_maximize),
            on_drag_start: Box::new(on_drag_start),
        }
    }

    pub fn default_size(viewport: Size<Pixels>) -> Size<Pixels> {
        size(
            (viewport.width * 0.45).clamp(px(520.0), px(960.0)),
            (viewport.height * 0.55).clamp(px(420.0), px(760.0)),
        )
    }

    fn render_about_body(&self, s: f32) -> AnyElement {
        let card_bg = rgb(0x1d1f24);
        let border_color = rgb(0x2e323b);
        let text_white = rgb(0xffffff);

        div()
                .flex()
                .flex_col()
                .flex_1()
                .size_full()
                .items_center()
                .justify_between()
                .py(px(16.0) * s)
                .px(px(20.0) * s)
                .gap(px(14.0) * s)
                // Top: App Title & Version
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(6.0) * s)
                        .child(
                            div()
                                .text_size(px(26.0) * s)
                                .font_weight(FontWeight::BOLD)
                                .text_color(text_white)
                                .child("M-Bir Desktop Shell"),
                        )
                        .child(
                            div()
                                .text_size(px(15.0) * s)
                                .text_color(text_white)
                                .child("Version 0.1.0"),
                        ),
                )
                // Middle: Scrollable FOSS Statement & Acknowledgments Card
                .child(
                    div()
                        .id("about-foss-scroll")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .w_full()
                        .max_w(px(520.0) * s)
                        .bg(card_bg)
                        .border_1()
                        .border_color(border_color)
                        .rounded(px(8.0) * s)
                        .p(px(14.0) * s)
                        .gap(px(12.0) * s)
                        .text_left()
                        .overflow_y_scroll()
                        // FOSS & License Section
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.0) * s)
                                .child(
                                    div()
                                        .text_size(px(14.0) * s)
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(text_white)
                                        .child("Free & Open Source Software"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5) * s)
                                        .text_color(text_white)
                                        .child(
                                            "M-Bir Desktop Shell is free and open-source software licensed \
                                             under the GNU General Public License v3.0 (GPLv3). You are \
                                             free to run, study, share, and modify this software under \
                                             the terms of the GPLv3.",
                                        ),
                                ),
                        )
                        // Subtle Divider
                        .child(div().w_full().h(px(1.0)).bg(border_color))
                        // Acknowledgments Section
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0) * s)
                                .child(
                                    div()
                                        .text_size(px(14.0) * s)
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(text_white)
                                        .child("Acknowledgments"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5) * s)
                                        .text_color(text_white)
                                        .child(
                                            "• Rust — Built with the Rust programming language for memory \
                                             safety, reliability, and native performance.",
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5) * s)
                                        .text_color(text_white)
                                        .child(
                                            "• GPUI — Powered by Zed Industries' GPU-accelerated UI \
                                             framework for smooth, high-framerate rendering.",
                                        ),
                                ),
                        ),
                )
                // Bottom Footer
                .child(
                    div()
                        .text_size(px(12.5) * s)
                        .text_color(text_white)
                        .child("Built with Rust & GPUI • GPLv3"),
                )
                .into_any_element()
    }

    fn render_changelog_body(&self, s: f32) -> AnyElement {
        let card_bg = rgb(0x1d1f24);
        let badge_bg = rgb(0x363b45);
        let border_color = rgb(0x2e323b);
        let text_white = rgb(0xffffff);

        let entries: &[(&str, &[&str])] = &[
            (
                "Version 0.0.3",
                &[
                    "Added animations for maximize, minimize, and close",
                    "Created dark theme",
                    "Created sidebar system",
                    "Moved window buttons to left vertical rail",
                    "Added drag ability to windows",
                    "Merged Changelog and About into one window with sliding views",
                ],
            ),
            (
                "Version 0.0.2",
                &[
                    "Added dock bar",
                    "Added intellihide to dock",
                    "Added animations to dock",
                    "Created About page",
                    "Created Changelog page",
                    "Created MasterWindow class",
                ],
            ),
            (
                "Version 0.0.1",
                &[
                    "Built basic desktop",
                    "Added original background image",
                    "Added menu bar",
                    "Added start menu",
                    "Added clock",
                    "Added date",
                ],
            ),
        ];

        div()
            .flex()
            .flex_col()
            .flex_1()
            .size_full()
            .items_center()
            .py(px(16.0) * s)
            .px(px(20.0) * s)
            .gap(px(14.0) * s)
            // Top Header
            .child(
                div()
                    .text_size(px(24.0) * s)
                    .font_weight(FontWeight::BOLD)
                    .text_color(text_white)
                    .child("Changelog"),
            )
            // Scrollable Release Cards
            .child(
                div()
                    .id("changelog-scroll")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .w_full()
                    .max_w(px(520.0) * s)
                    .gap(px(10.0) * s)
                    .text_left()
                    .overflow_y_scroll()
                    .children(entries.iter().map(|(version, items)| {
                        div()
                            .flex()
                            .flex_col()
                            .w_full()
                            .bg(card_bg)
                            .border_1()
                            .border_color(border_color)
                            .rounded(px(8.0) * s)
                            .p(px(12.0) * s)
                            .gap(px(8.0) * s)
                            // Version Pill Header
                            .child(
                                div().flex().flex_row().items_center().child(
                                    div()
                                        .px(px(8.0) * s)
                                        .py(px(2.0) * s)
                                        .rounded(px(4.0) * s)
                                        .bg(badge_bg)
                                        .text_size(px(13.0) * s)
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(text_white)
                                        .child(*version),
                                ),
                            )
                            // Bullet List of Changes
                            .child(div().flex().flex_col().gap(px(4.0) * s).children(
                                items.iter().map(|item| {
                                    div()
                                        .text_size(px(12.5) * s)
                                        .text_color(text_white)
                                        .child(format!("• {}", item))
                                }),
                            ))
                    })),
            )
            .into_any_element()
    }

    fn render_tab(&self, tab: AboutTab, s: f32) -> AnyElement {
        match tab {
            AboutTab::AboutMbir => self.render_about_body(s),
            AboutTab::Changelog => self.render_changelog_body(s),
        }
    }
}

impl Render for AboutView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let bar_height = (viewport.height * 0.022).clamp(px(26.0), px(40.0));
        let def = Self::default_size(viewport);

        let height = if self.maximized {
            viewport.height - bar_height
        } else {
            def.height
        };
        // Combine resolution multiplier with the window's open/minimize animation scale
        let res_scale = (viewport.height / px(1080.0)).clamp(0.85, 1.5);
        let s = self.scale * res_scale;

        let is_about = self.active_tab == AboutTab::AboutMbir;
        let is_changelog = self.active_tab == AboutTab::Changelog;

        let tab_selected_bg = rgb(0x363b45);
        let tab_hover_bg = rgb(0x262930);
        let text_white = rgb(0xffffff);

        let sidebar = div()
            .flex()
            .flex_col()
            .gap(px(4.0) * s)
            .text_size(px(14.0) * s)
            .text_color(text_white)
            .child(
                div()
                    .id("sidebar-about-mbir")
                    .px(px(10.0) * s)
                    .py(px(6.0) * s)
                    .rounded_sm()
                    .text_color(text_white)
                    .cursor_pointer()
                    .when(is_about, |d| {
                        d.bg(tab_selected_bg).font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!is_about, |d| d.hover(|st| st.bg(tab_hover_bg)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.active_tab != AboutTab::AboutMbir {
                            this.prev_tab = this.active_tab;
                            this.active_tab = AboutTab::AboutMbir;
                            this.tab_anim = 0.0;
                            this.tab_last_frame = None;
                            cx.notify();
                        }
                    }))
                    .child("About Mbir"),
            )
            .child(
                div()
                    .id("sidebar-changelog")
                    .px(px(10.0) * s)
                    .py(px(6.0) * s)
                    .rounded_sm()
                    .text_color(text_white)
                    .cursor_pointer()
                    .when(is_changelog, |d| {
                        d.bg(tab_selected_bg).font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!is_changelog, |d| d.hover(|st| st.bg(tab_hover_bg)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.active_tab != AboutTab::Changelog {
                            this.prev_tab = this.active_tab;
                            this.active_tab = AboutTab::Changelog;
                            this.tab_anim = 0.0;
                            this.tab_last_frame = None;
                            cx.notify();
                        }
                    }))
                    .child("Changelog"),
            );

        // Advance tab transition toward 1.0
        if self.tab_anim < 0.999 {
            let now = Instant::now();
            let dt = self
                .tab_last_frame
                .map(|prev| now.duration_since(prev).as_secs_f32())
                .unwrap_or(0.016)
                .min(0.05);
            self.tab_last_frame = Some(now);

            let speed = 1.0 / 0.38; // 260ms smooth page push
            self.tab_anim = (self.tab_anim + dt * speed).min(1.0);
            window.request_animation_frame();
        } else {
            self.tab_anim = 1.0;
            self.tab_last_frame = None;
        }

        // Cubic ease-in-out for a natural full-page slide
        let t = self.tab_anim;
        let eased = if t < 0.5 {
            4.0 * t * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
        };

        // +1.0 = clicked lower item (both pages slide UP)
        // -1.0 = clicked higher item (both pages slide DOWN)
        let dir = match (self.prev_tab, self.active_tab) {
            (AboutTab::AboutMbir, AboutTab::Changelog) => 1.0,
            (AboutTab::Changelog, AboutTab::AboutMbir) => -1.0,
            _ => 0.0,
        };

        // Travel distance matches the inner content pane height
        let travel = height - px(32.0) * self.scale;
        let incoming_y = travel * (1.0 - eased) * dir;
        let outgoing_y = -travel * eased * dir;

        let is_animating = self.tab_anim < 0.999 && self.prev_tab != self.active_tab;

        let body = div()
            .relative()
            .flex_1()
            .size_full()
            // Outgoing page (only rendered while sliding out)
            .when(is_animating, |container| {
                container.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(outgoing_y)
                        .h_full()
                        .flex()
                        .flex_col()
                        .child(self.render_tab(self.prev_tab, s)),
                )
            })
            // Incoming / active page
            .child(
                div()
                    .when(is_animating, |d| {
                        d.absolute().left_0().right_0().top(incoming_y).h_full()
                    })
                    .when(!is_animating, |d| d.flex_1().size_full())
                    .flex()
                    .flex_col()
                    .child(self.render_tab(self.active_tab, s)),
            );

        MasterWindow::new(body)
            .origin(self.origin)
            .size(def.width, def.height)
            .scale(self.scale)
            .maximized(self.maximized)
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
