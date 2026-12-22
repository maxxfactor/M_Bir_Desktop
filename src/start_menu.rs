use gpui::{
    Context, Deferred, Div, MouseButton, Pixels, Size, Window, deferred, div, prelude::*, px, rgb,
    rgba,
};

pub trait StartMenuHost: Sized + 'static {
    fn close_start_menu(&mut self, cx: &mut Context<Self>);
    fn set_start_menu_category(&mut self, index: usize, cx: &mut Context<Self>);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartMenuAction {
    OpenBrowser,
    OpenSettings,
    OpenAbout,
    QuitShell,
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

    pub fn render<V: StartMenuHost>(
        &self,
        anchor_x: Pixels,
        bar_height: Pixels,
        viewport: Size<Pixels>,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, StartMenuAction, &mut Window, &mut Context<V>) + 'static,
    ) -> Option<Deferred> {
        if !self.is_open {
            return None;
        }

        let menu_w = (viewport.width * 0.28).clamp(px(440.0), px(680.0));
        let menu_h = (viewport.height * 0.48).clamp(px(380.0), px(620.0));
        let sidebar_w = (menu_w * 0.34).clamp(px(150.0), px(220.0));

        let categories = ["Favorites", "Internet", "System"];

        let apps: Vec<(&'static str, StartMenuAction)> = match self.selected_category {
            0 => vec![
                ("Browser", StartMenuAction::OpenBrowser),
                ("Settings", StartMenuAction::OpenSettings),
                ("About M-Bir", StartMenuAction::OpenAbout),
            ],
            1 => vec![("Browser", StartMenuAction::OpenBrowser)],
            2 => vec![
                ("Settings", StartMenuAction::OpenSettings),
                ("About M-Bir", StartMenuAction::OpenAbout),
            ],
            _ => vec![],
        };

        let on_action_quit = std::rc::Rc::new(on_action);
        let on_action_items = on_action_quit.clone();

        Some(
            deferred(
                div()
                    .id("start-menu-overlay")
                    .absolute()
                    .inset_0()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this: &mut V, _ev, _window, cx| {
                            this.close_start_menu(cx);
                        }),
                    )
                    .child(
                        div()
                            .id("start-menu-panel")
                            .absolute()
                            .left(anchor_x)
                            .top(bar_height + px(2.0))
                            .w(menu_w)
                            .h(menu_h)
                            .bg(rgba(0x28282ef2))
                            .border_2()
                            .border_color(rgb(0x8f4a09))
                            .rounded(px(8.0))
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .overflow_hidden()
                            .on_mouse_down(MouseButton::Left, |_ev, _window, cx| {
                                cx.stop_propagation();
                            })
                            .child(self.render_body(
                                sidebar_w,
                                &categories,
                                &apps,
                                cx,
                                on_action_items,
                            ))
                            .child(self.render_footer(cx, on_action_quit)),
                    ),
            )
            .with_priority(10),
        )
    }

    fn render_body<V: StartMenuHost>(
        &self,
        sidebar_w: Pixels,
        categories: &[&'static str],
        apps: &[(&'static str, StartMenuAction)],
        cx: &mut Context<V>,
        on_action: std::rc::Rc<
            impl Fn(&mut V, StartMenuAction, &mut Window, &mut Context<V>) + 'static,
        >,
    ) -> Div {
        div()
            .flex_1()
            .flex()
            .flex_row()
            .child(
                div()
                    .w(sidebar_w)
                    .h_full()
                    .bg(rgba(0x1f1f24cc))
                    .border_r_1()
                    .border_color(rgba(0x8f4a0966))
                    .p(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(categories.iter().enumerate().map(|(idx, label)| {
                        let is_selected = self.selected_category == idx;
                        div()
                            .id(("start-cat", idx))
                            .px(px(10.0))
                            .py(px(6.0))
                            .rounded(px(5.0))
                            .text_size(px(14.0))
                            .text_color(rgb(0xffffff))
                            .bg(if is_selected {
                                rgb(0x8f4a09)
                            } else {
                                rgba(0x00000000)
                            })
                            .hover(|s| {
                                if is_selected {
                                    s
                                } else {
                                    s.bg(rgba(0x8f4a0955))
                                }
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this: &mut V, _ev, _window, cx| {
                                    this.set_start_menu_category(idx, cx);
                                }),
                            )
                            .child(*label)
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .p(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(apps.iter().enumerate().map(|(idx, (name, action))| {
                        let action = action.clone();
                        let on_action = on_action.clone();
                        div()
                            .id(("start-app", idx))
                            .px(px(10.0))
                            .py(px(8.0))
                            .rounded(px(5.0))
                            .text_size(px(14.0))
                            .text_color(rgb(0xffffff))
                            .hover(|s| s.bg(rgb(0x8f4a09)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this: &mut V, _ev, window, cx| {
                                    this.close_start_menu(cx);
                                    on_action(this, action.clone(), window, cx);
                                }),
                            )
                            .child(*name)
                    })),
            )
    }

    fn render_footer<V: StartMenuHost>(
        &self,
        cx: &mut Context<V>,
        on_action: std::rc::Rc<
            impl Fn(&mut V, StartMenuAction, &mut Window, &mut Context<V>) + 'static,
        >,
    ) -> Div {
        div()
            .h(px(40.0))
            .px(px(12.0))
            .bg(rgba(0x1a1a1fee))
            .border_t_1()
            .border_color(rgba(0x8f4a0988))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgba(0xffffff99))
                    .child("M-Bir Desktop"),
            )
            .child(
                div()
                    .id("start-menu-quit")
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded(px(4.0))
                    .text_size(px(13.0))
                    .text_color(rgb(0xffffff))
                    .bg(rgba(0x8f4a0988))
                    .hover(|s| s.bg(rgb(0xb86214)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this: &mut V, _ev, window, cx| {
                            this.close_start_menu(cx);
                            on_action(this, StartMenuAction::QuitShell, window, cx);
                        }),
                    )
                    .child("Shut Down"),
            )
    }
}
