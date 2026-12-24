use gpui::prelude::FluentBuilder;
use gpui::*;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppId {
    Browser,
    Settings,
    About,
    // Add future apps here
}

#[derive(Clone, Debug)]
pub struct DockApp {
    pub id: AppId,
    pub label: &'static str,
    pub description: &'static str,
    pub icon_path: &'static str,
    pub is_pinned: bool,
    pub is_running: bool,
    pub hover_progress: f32,
    pub click_progress: f32, // 0.0 = idle, 1.0 -> 0.0 = click pulse
}

pub struct Dock {
    pub apps: Vec<DockApp>,
    pub edge_hovered: bool,
    pub hovered_app: Option<AppId>,
    pub progress: f32, // 1.0 = fully visible, 0.0 = fully hidden
    last_anim_time: Option<Instant>,
    hover_exit_time: Option<Instant>,
}

impl Dock {
    pub fn new() -> Self {
        Self {
            apps: vec![
                DockApp {
                    id: AppId::Browser,
                    label: "Browser",
                    description: "Browser — Browse the web",
                    icon_path: "images/browser.png",
                    is_pinned: true,
                    is_running: false,
                    hover_progress: 0.0,
                    click_progress: 0.0,
                },
                DockApp {
                    id: AppId::Settings,
                    label: "Settings",
                    description: "Settings — System preferences",
                    icon_path: "images/settings.png",
                    is_pinned: true,
                    is_running: false,
                    hover_progress: 0.0,
                    click_progress: 0.0,
                },
                DockApp {
                    id: AppId::About,
                    label: "About M-Bir",
                    description: "About M-Bir",
                    icon_path: "images/about.png",
                    is_pinned: true,
                    is_running: false,
                    hover_progress: 0.0,
                    click_progress: 0.0,
                },
            ],
            edge_hovered: false,
            hovered_app: None,
            progress: 1.0, // Start visible on boot
            last_anim_time: None,
            hover_exit_time: None,
        }
    }

    pub fn set_running(&mut self, id: AppId, running: bool) {
        if let Some(app) = self.apps.iter_mut().find(|a| a.id == id) {
            app.is_running = running;
        }
    }

    pub fn trigger_click(&mut self, id: &AppId) {
        if let Some(app) = self.apps.iter_mut().find(|a| &a.id == id) {
            app.click_progress = 1.0;
        }
    }

    /// Determines whether the dock should be visible based on window overlap and edge hover.
    pub fn set_edge_hovered(&mut self, hovered: bool) {
        self.edge_hovered = hovered;
        if hovered {
            self.hover_exit_time = None;
        } else if self.hover_exit_time.is_none() {
            self.hover_exit_time = Some(Instant::now());
        }
    }

    /// Determines whether the dock should be visible based on window overlap and edge hover.
    pub fn is_visible(&self, viewport: Size<Pixels>, window_rects: &[Bounds<Pixels>]) -> bool {
        if self.edge_hovered {
            return true;
        }

        // Keep dock open for 300ms after leaving the hover zone so touching the screen edge doesn't close it
        if let Some(exit_time) = self.hover_exit_time {
            if exit_time.elapsed().as_millis() < 300 {
                return true;
            }
        }

        // Reserve bottom ~84px (dock height + bottom margin) as the dock zone
        let dock_top = viewport.height - px(84.0);

        let is_obstructed = window_rects.iter().any(|rect| {
            let window_bottom = rect.origin.y + rect.size.height;
            window_bottom > dock_top
        });

        !is_obstructed
    }

    pub fn update_animation(
        &mut self,
        viewport: Size<Pixels>,
        window_rects: &[Bounds<Pixels>],
        window: &mut Window,
    ) {
        let now = Instant::now();
        let dt = self
            .last_anim_time
            .map(|prev| now.duration_since(prev).as_secs_f32())
            .unwrap_or(1.0 / 60.0)
            .min(0.05);

        let mut animating = false;

        // 1. Animate dock slide up/down
        let target = if self.is_visible(viewport, window_rects) {
            1.0_f32
        } else {
            0.0_f32
        };

        if (self.progress - target).abs() > 0.001 {
            let speed = 6.0;
            if self.progress < target {
                self.progress = (self.progress + speed * dt).min(target);
            } else {
                self.progress = (self.progress - speed * dt).max(target);
            }
            animating = true;
        } else {
            self.progress = target;
        }

        // 2. Animate each icon's hover zoom & leap (~100ms)
        let allow_hover = self.progress > 0.95;
        let icon_speed = 10.0;
        for app in &mut self.apps {
            let icon_target = if allow_hover && self.hovered_app.as_ref() == Some(&app.id) {
                1.0_f32
            } else {
                0.0_f32
            };

            if app.click_progress > 0.0 {
                let click_speed = 5.5; // ~180ms full press-and-release pulse
                app.click_progress = (app.click_progress - click_speed * dt).max(0.0);
                animating = true;
            }

            if (app.hover_progress - icon_target).abs() > 0.001 {
                if app.hover_progress < icon_target {
                    app.hover_progress = (app.hover_progress + icon_speed * dt).min(icon_target);
                } else {
                    app.hover_progress = (app.hover_progress - icon_speed * dt).max(icon_target);
                }
                animating = true;
            } else {
                app.hover_progress = icon_target;
            }
        }

        // Keep ticking if either animation is active or the 300ms exit timer is running
        let in_exit_grace = self
            .hover_exit_time
            .map(|t| t.elapsed().as_millis() < 300)
            .unwrap_or(false);

        if animating || in_exit_grace {
            self.last_anim_time = Some(now);
            window.request_animation_frame();
        } else {
            self.last_anim_time = None;
            if !in_exit_grace {
                self.hover_exit_time = None;
            }
        }
    }

    pub fn render<V: 'static>(
        &self,
        _viewport: Size<Pixels>,
        _window_rects: &[Bounds<Pixels>],
        cx: &mut Context<V>,
        on_launch: impl Fn(&AppId, &mut V, &mut Window, &mut Context<V>) + Clone + 'static,
        on_edge_hover: impl Fn(bool, &mut V, &mut Window, &mut Context<V>) + Clone + 'static,
        on_icon_hover: impl Fn(Option<AppId>, &mut V, &mut Window, &mut Context<V>) + Clone + 'static,
    ) -> impl IntoElement {
        let allow_tooltip = self.progress > 0.95;

        // Dark mode layered palette (matches MasterWindow, AboutView, & StartMenu)
        let dock_bg = rgba(0x1d1f24eb); // Frosted mid-slate dock pill
        let border_color = rgb(0x2e323b); // Subtle slate border & divider

        // Left side: all pinned apps
        let pinned_apps: Vec<DockApp> = self.apps.iter().filter(|a| a.is_pinned).cloned().collect();

        // Right side: apps that are running AND not already pinned on the left
        let running_unpinned_apps: Vec<DockApp> = self
            .apps
            .iter()
            .filter(|a| !a.is_pinned && a.is_running)
            .cloned()
            .collect();

        let show_divider = !pinned_apps.is_empty() && !running_unpinned_apps.is_empty();

        let mut pinned_elements = Vec::with_capacity(pinned_apps.len());
        for app in pinned_apps {
            let is_hovered = allow_tooltip && self.hovered_app.as_ref() == Some(&app.id);
            pinned_elements.push(Self::render_dock_icon(
                app,
                is_hovered,
                cx,
                on_launch.clone(),
                on_icon_hover.clone(),
            ));
        }

        let mut running_elements = Vec::with_capacity(running_unpinned_apps.len());
        for app in running_unpinned_apps {
            let is_hovered = allow_tooltip && self.hovered_app.as_ref() == Some(&app.id);
            running_elements.push(Self::render_dock_icon(
                app,
                is_hovered,
                cx,
                on_launch.clone(),
                on_icon_hover.clone(),
            ));
        }

        // Cubic ease-out curve for smooth deceleration
        let eased = 1.0 - (1.0 - self.progress).powi(3);
        let current_mb = -95.0 + (12.0 - (-95.0)) * eased;

        let hover_zone_height = if self.edge_hovered || self.progress > 0.05 {
            px(170.0)
        } else {
            px(40.0)
        };

        div()
            .id("dock-zone")
            .absolute()
            .bottom_0()
            .left_0()
            .w_full()
            .h(hover_zone_height)
            .flex()
            .flex_col()
            .items_center()
            .justify_end()
            .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                on_edge_hover(*hovered, this, window, cx);
            }))
            // Animated Dock Container
            .when(self.progress > 0.001, |parent| {
                parent.child(
                    div()
                        .id("dock-container")
                        .mb(px(current_mb))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(18.0))
                        .bg(dock_bg)
                        .border_3()
                        .border_color(border_color)
                        .shadow_lg()
                        .flex()
                        .flex_row()
                        .items_end()
                        .gap(px(10.0))
                        // Left group: Pinned Apps
                        .children(pinned_elements)
                        // Divider (only appears when running unpinned apps exist)
                        .when(show_divider, |dock| {
                            dock.child(div().w(px(1.5)).h(px(40.0)).mx(px(4.0)).bg(border_color))
                        })
                        // Right group: Running Unpinned Apps
                        .children(running_elements),
                )
            })
    }

    fn render_dock_icon<V: 'static>(
        app: DockApp,
        is_hovered: bool,
        cx: &mut Context<V>,
        on_launch: impl Fn(&AppId, &mut V, &mut Window, &mut Context<V>) + 'static,
        on_icon_hover: impl Fn(Option<AppId>, &mut V, &mut Window, &mut Context<V>) + 'static,
    ) -> Stateful<Div> {
        let app_id = app.id.clone();
        let hover_id = app.id.clone();

        // Dark mode layered palette
        let tile_bg = rgb(0x262930); // Matches left window rail & Start Menu items
        let tile_hover_bg = rgb(0x363b45); // Matches selected sidebar tab
        let tile_border = rgb(0x2e323b); // Subtle rim at rest
        let tile_hover_border = rgb(0x4a505e); // Crisp slate highlight when zoomed
        let text_white = rgb(0xffffff);

        let t = 1.0 - (1.0 - app.hover_progress).powi(3);
        let click_dip = (app.click_progress * std::f32::consts::PI).sin();
        let is_lifted = app.hover_progress > 0.01 || app.click_progress > 0.01;

        let box_size = px(56.0 + 12.0 * t - 6.0 * click_dip);
        let img_size = px(76.0 + 16.0 * t - 8.0 * click_dip);
        let bottom_offset = px((12.0 * t - 6.0 * click_dip).max(0.0));

        let floating_tile = div()
            .absolute()
            .bottom(bottom_offset)
            .w(box_size)
            .h(box_size)
            .rounded(px(12.0))
            .bg(if is_hovered { tile_hover_bg } else { tile_bg })
            .border_3()
            .border_color(if is_hovered {
                tile_hover_border
            } else {
                tile_border
            })
            .shadow_md()
            .flex()
            .items_center()
            .justify_center()
            .child(
                img(std::path::PathBuf::from(app.icon_path))
                    .w(img_size)
                    .h(img_size)
                    .object_fit(ObjectFit::Contain),
            );

        div()
            .id(SharedString::from(format!("dock-item-{}", app.label)))
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.0))
            .cursor_pointer()
            .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                let next = if *hovered {
                    Some(hover_id.clone())
                } else {
                    None
                };
                on_icon_hover(next, this, window, cx);
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_launch(&app_id, this, window, cx);
            }))
            // Hover tooltip bar above the icon
            .when(is_hovered, |this| {
                this.child(
                    div()
                        .absolute()
                        .bottom(px(96.0))
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(px(6.0))
                        .bg(tile_bg)
                        .border_1()
                        .border_color(tile_hover_border)
                        .shadow_md()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(text_white)
                        .whitespace_nowrap()
                        .child(app.description),
                )
            })
            // Icon container
            .child(
                div()
                    .relative()
                    .w(px(56.0))
                    .h(px(56.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(if is_lifted {
                        deferred(floating_tile).with_priority(2).into_any_element()
                    } else {
                        floating_tile.into_any_element()
                    }),
            )
            // Active app indicator dot
            .child(
                div()
                    .w(px(5.0))
                    .h(px(5.0))
                    .rounded_full()
                    .when(app.is_running, |dot| dot.bg(text_white)),
            )
    }
}
