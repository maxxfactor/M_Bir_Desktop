use crate::master_window::MasterWindow;
use gpui::*;
use raw_window_handle::HasWindowHandle;
use std::rc::Rc;
use wry::{
    Rect as WryRect, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows,
    dpi::{LogicalPosition, LogicalSize},
};

pub struct WebViewPage {
    pub origin: Point<Pixels>,
    pub scale: f32,
    pub maximized: bool,
    pub bottom_occluded: Pixels,
    sidebar_open: bool,

    url_focus: FocusHandle,
    is_editing_url: bool,
    url_input: String,
    current_url: String,
    web_context: Option<WebContext>,
    webview: Option<Rc<WebView>>,
    creating_webview: bool,
    host_hwnd: Option<isize>,
    raw_bounds: Option<Bounds<Pixels>>,
    last_bounds: Option<Bounds<Pixels>>,
    is_visible: bool,

    on_close: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_minimize: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_maximize: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    on_drag_start: Option<Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>>,
}

impl Focusable for WebViewPage {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.url_focus.clone()
    }
}

impl WebViewPage {
    pub fn new(
        on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_minimize: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_maximize: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_drag_start: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let initial_url = "https://duckduckgo.com".to_string();
        Self {
            origin: point(px(0.0), px(0.0)),
            scale: 1.0,
            maximized: false,
            bottom_occluded: px(20.0),
            sidebar_open: true,
            url_focus: cx.focus_handle(),
            is_editing_url: false,
            url_input: initial_url.clone(),
            current_url: initial_url,
            web_context: None,
            webview: None,
            creating_webview: false,
            host_hwnd: None,
            raw_bounds: None,
            last_bounds: None,
            is_visible: true,
            on_close: Some(Rc::new(on_close)),
            on_minimize: Some(Rc::new(on_minimize)),
            on_maximize: Some(Rc::new(on_maximize)),
            on_drag_start: Some(Rc::new(on_drag_start)),
        }
    }

    pub fn default_size(viewport: Size<Pixels>) -> Size<Pixels> {
        let w = (viewport.width * 0.72).clamp(px(900.0), px(1850.0));
        let h = (viewport.height * 0.78).clamp(px(620.0), px(1150.0));
        size(w, h)
    }

    pub fn set_visible(&mut self, visible: bool) {
        if self.is_visible != visible {
            self.is_visible = visible;
            if let Some(ref view) = self.webview {
                let _ = view.set_visible(visible);
            }
            #[cfg(target_os = "windows")]
            if let Some(host) = self.host_hwnd {
                use windows_sys::Win32::UI::WindowsAndMessaging::{
                    SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow,
                };
                unsafe {
                    ShowWindow(
                        host as *mut core::ffi::c_void,
                        if visible { SW_SHOWNOACTIVATE } else { SW_HIDE },
                    );
                }
            }
        }
    }

    /// Immediately shrinks or expands the native WebView2 host window when the dock slides up or down
    pub fn set_dock_occluded(&mut self, dock_h: Pixels, window: &Window) {
        let clamped_dock = dock_h.max(px(20.0));
        if self.bottom_occluded == clamped_dock {
            return;
        }
        self.bottom_occluded = clamped_dock;

        let Some(bounds) = self.raw_bounds else {
            return;
        };

        let viewport_h = window.viewport_size().height;
        let max_bottom = (viewport_h - clamped_dock).max(bounds.origin.y + px(1.0));
        let clipped_h = bounds
            .size
            .height
            .min(max_bottom - bounds.origin.y)
            .max(px(1.0));

        let sf = window.scale_factor();
        let phys_x = (bounds.origin.x.as_f32() * sf).round() as i32;
        let phys_y = (bounds.origin.y.as_f32() * sf).round() as i32;
        let phys_w = ((bounds.size.width.as_f32() * sf).round() as i32).max(1);
        let phys_h = ((clipped_h.as_f32() * sf).round() as i32).max(1);

        let log_w = bounds.size.width.as_f32().max(1.0) as f64;
        let log_h = clipped_h.as_f32().max(1.0) as f64;

        self.last_bounds = Some(Bounds {
            origin: point(px(phys_x as f32), px(phys_y as f32)),
            size: size(px(phys_w as f32), px(phys_h as f32)),
        });

        #[cfg(target_os = "windows")]
        if let (Some(view), Some(host)) = (&self.webview, self.host_hwnd) {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
            };
            unsafe {
                SetWindowPos(
                    host as *mut core::ffi::c_void,
                    core::ptr::null_mut(),
                    phys_x,
                    phys_y,
                    phys_w,
                    phys_h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            let _ = view.set_bounds(WryRect {
                position: LogicalPosition::new(0.0, 0.0).into(),
                size: LogicalSize::new(log_w, log_h).into(),
            });
        }
    }

    pub fn navigate_to(&mut self, raw: &str, cx: &mut Context<Self>) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        let formatted = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            trimmed.to_string()
        } else if trimmed.contains('.') && !trimmed.contains(' ') {
            format!("https://{}", trimmed)
        } else {
            let encoded = trimmed.replace(' ', "+");
            format!("https://duckduckgo.com{}", encoded)
        };

        self.current_url = formatted.clone();
        self.url_input = formatted.clone();
        self.is_editing_url = false;
        if let Some(ref view) = self.webview {
            let _ = view.load_url(&formatted);
        }
        cx.notify();
    }

    fn ensure_webview(
        &mut self,
        window: &mut Window,
        bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.raw_bounds = Some(bounds);

        let viewport_h = window.viewport_size().height;
        let effective_occluded = self.bottom_occluded.max(px(20.0));
        let max_bottom = (viewport_h - effective_occluded).max(bounds.origin.y + px(1.0));
        let clipped_h = bounds
            .size
            .height
            .min(max_bottom - bounds.origin.y)
            .max(px(1.0));

        let scale_factor = window.scale_factor();

        // Physical pixels for Win32 APIs (SetWindowPos / CreateWindowExW)
        let phys_x = (bounds.origin.x.as_f32() * scale_factor).round() as i32;
        let phys_y = (bounds.origin.y.as_f32() * scale_factor).round() as i32;
        let phys_w = ((bounds.size.width.as_f32() * scale_factor).round() as i32).max(1);
        let phys_h = ((clipped_h.as_f32() * scale_factor).round() as i32).max(1);

        // Logical pixels for wry's LogicalSize
        let log_w = bounds.size.width.as_f32().max(1.0) as f64;
        let log_h = clipped_h.as_f32().max(1.0) as f64;

        let snapped = Bounds {
            origin: point(px(phys_x as f32), px(phys_y as f32)),
            size: size(px(phys_w as f32), px(phys_h as f32)),
        };
        self.last_bounds = Some(snapped);

        #[cfg(target_os = "windows")]
        if let (Some(view), Some(host)) = (&self.webview, self.host_hwnd) {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
            };
            unsafe {
                SetWindowPos(
                    host as *mut core::ffi::c_void,
                    core::ptr::null_mut(),
                    phys_x,
                    phys_y,
                    phys_w,
                    phys_h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            let _ = view.set_bounds(WryRect {
                position: LogicalPosition::new(0.0, 0.0).into(),
                size: LogicalSize::new(log_w, log_h).into(),
            });
            return;
        }

        if self.creating_webview {
            return;
        }
        self.creating_webview = true;

        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            self.creating_webview = false;
            return;
        };

        #[cfg(target_os = "windows")]
        let owner_hwnd = match handle.as_raw() {
            raw_window_handle::RawWindowHandle::Win32(win32) => win32.hwnd.get(),
            _ => {
                self.creating_webview = false;
                return;
            }
        };

        let initial_url = self.current_url.clone();
        let initial_visible = self.is_visible;

        cx.spawn(async move |this, cx| {
            #[cfg(target_os = "windows")]
            let (host_isize, web_context, built) = {
                use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
                use windows_sys::Win32::UI::WindowsAndMessaging::{
                    CreateWindowExW, DefWindowProcW, GWLP_HWNDPARENT, RegisterClassW,
                    SW_SHOWNOACTIVATE, SetWindowLongPtrW, ShowWindow, WNDCLASSW, WS_EX_TOOLWINDOW,
                    WS_POPUP,
                };

                let class_name: Vec<u16> = "MbirWebHost\0".encode_utf16().collect();
                let hinstance = unsafe { GetModuleHandleW(core::ptr::null()) };
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(DefWindowProcW),
                    hInstance: hinstance,
                    lpszClassName: class_name.as_ptr(),
                    ..unsafe { core::mem::zeroed() }
                };
                unsafe { RegisterClassW(&wc) };
                let host = unsafe {
                    CreateWindowExW(
                        WS_EX_TOOLWINDOW,
                        class_name.as_ptr(),
                        core::ptr::null(),
                        WS_POPUP,
                        phys_x,
                        phys_y,
                        phys_w,
                        phys_h,
                        owner_hwnd as *mut core::ffi::c_void,
                        core::ptr::null_mut(),
                        hinstance,
                        core::ptr::null(),
                    )
                };
                unsafe {
                    SetWindowLongPtrW(host, GWLP_HWNDPARENT, owner_hwnd);
                    if initial_visible {
                        ShowWindow(host, SW_SHOWNOACTIVATE);
                    }
                }
                let non_zero = std::num::NonZeroIsize::new(host as isize).unwrap();
                let win32_handle = raw_window_handle::Win32WindowHandle::new(non_zero);
                let raw = raw_window_handle::RawWindowHandle::Win32(win32_handle);
                struct RawHandleWrapper(raw_window_handle::RawWindowHandle);
                impl HasWindowHandle for RawHandleWrapper {
                    fn window_handle(
                        &self,
                    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError>
                    {
                        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(self.0) })
                    }
                }
                let wrapper = RawHandleWrapper(raw);
                let mut web_context = WebContext::default();
                let view = WebViewBuilder::with_web_context(&mut web_context)
                    .with_additional_browser_args("--disable-gpu-compositing")
                    .with_url(&initial_url)
                    .with_bounds(WryRect {
                        position: LogicalPosition::new(0.0, 0.0).into(),
                        size: LogicalSize::new(log_w, log_h).into(),
                    })
                    .with_visible(initial_visible)
                    .build_as_child(&wrapper);
                (host as isize, web_context, view)
            };
            let _ = this.update(cx, |page, _cx| {
                page.creating_webview = false;
                if let Ok(view) = built {
                    page.host_hwnd = Some(host_isize);
                    page.web_context = Some(web_context);
                    page.webview = Some(Rc::new(view));
                }
            });
        })
        .detach();
    }
}
impl Drop for WebViewPage {
    fn drop(&mut self) {
        self.webview = None;
        #[cfg(target_os = "windows")]
        if let Some(host) = self.host_hwnd.take() {
            use windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow;
            unsafe {
                DestroyWindow(host as *mut core::ffi::c_void);
            }
        }
    }
}
impl Render for WebViewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let res_scale = (viewport.height / px(1080.0)).clamp(1.0, 1.5);
        let ui_s = self.scale * res_scale;
        let default_sz = Self::default_size(viewport);
        let surface_bg = rgb(0x1f2229);
        let input_bg = rgb(0x14161b);
        let btn_hover = rgb(0x2d323d);
        let divider_color = rgb(0x2a2e38);
        let accent_border = rgb(0x528bff);
        let border_subtle = rgb(0x2e323b);
        let text_white = rgb(0xf0f2f5);
        let text_muted = rgb(0x8e95a5);
        let url_focused = self.url_focus.is_focused(window);
        let entity = cx.entity().clone();
        // 1. Arc / Zen / Dia Vertical Sidebar
        let sidebar = div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.0) * ui_s)
            // Top Row: Back, Forward, Reload
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(6.0) * ui_s)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0) * ui_s)
                            .child(
                                div()
                                    .id("web-back")
                                    .px(px(10.0) * ui_s)
                                    .py(px(6.0) * ui_s)
                                    .rounded(px(6.0) * ui_s)
                                    .text_size(px(20.0) * ui_s)
                                    .text_color(text_white)
                                    .hover(|s| s.bg(btn_hover))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, _| {
                                        if let Some(ref view) = this.webview {
                                            let _ = view.evaluate_script("window.history.back()");
                                        }
                                    }))
                                    .child("←"),
                            )
                            .child(
                                div()
                                    .id("web-forward")
                                    .px(px(10.0) * ui_s)
                                    .py(px(6.0) * ui_s)
                                    .rounded(px(6.0) * ui_s)
                                    .text_size(px(20.0) * ui_s)
                                    .text_color(text_white)
                                    .hover(|s| s.bg(btn_hover))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, _| {
                                        if let Some(ref view) = this.webview {
                                            let _ =
                                                view.evaluate_script("window.history.forward()");
                                        }
                                    }))
                                    .child("→"),
                            ),
                    )
                    .child(
                        div()
                            .id("web-reload")
                            .px(px(10.0) * ui_s)
                            .py(px(6.0) * ui_s)
                            .rounded(px(6.0) * ui_s)
                            .text_size(px(20.0) * ui_s)
                            .text_color(text_white)
                            .hover(|s| s.bg(btn_hover))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, _| {
                                if let Some(ref view) = this.webview {
                                    let _ = view.reload();
                                }
                            }))
                            .child("↻"),
                    ),
            )
            // Editable Arc-style Pill URL Bar
            .child(
                div()
                    .id("web-url-bar")
                    .track_focus(&self.url_focus)
                    .w_full()
                    .h(px(40.0) * ui_s)
                    .px(px(10.0) * ui_s)
                    .bg(input_bg)
                    .border_1()
                    .border_color(if url_focused {
                        accent_border
                    } else {
                        border_subtle
                    })
                    .rounded(px(8.0) * ui_s)
                    .flex()
                    .items_center()
                    .text_size(px(16.0) * ui_s)
                    .text_color(text_white)
                    .cursor_text()
                    .overflow_hidden()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            window.focus(&this.url_focus, cx);
                            if !this.is_editing_url {
                                this.is_editing_url = true;
                                this.url_input.clear();
                            }
                            cx.notify();
                        }),
                    )
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                        let key = ev.keystroke.key.as_str();
                        match key {
                            "enter" => {
                                let target = this.url_input.clone();
                                this.navigate_to(&target, cx);
                            }
                            "escape" => {
                                this.url_input = this.current_url.clone();
                                this.is_editing_url = false;
                                cx.notify();
                            }
                            "backspace" => {
                                this.url_input.pop();
                                cx.notify();
                            }
                            "space" => {
                                this.url_input.push(' ');
                                cx.notify();
                            }
                            _ => {
                                if let Some(ref ch) = ev.keystroke.key_char {
                                    if !ev.keystroke.modifiers.control
                                        && !ev.keystroke.modifiers.platform
                                    {
                                        this.url_input.push_str(ch);
                                        cx.notify();
                                    }
                                }
                            }
                        }
                    }))
                    .child(if self.url_input.is_empty() && url_focused {
                        "Search or enter URL...".to_string()
                    } else if url_focused {
                        format!("{}|", self.url_input)
                    } else {
                        self.url_input.clone()
                    }),
            )
            // Subtle Separator
            .child(div().w_full().h(px(1.0)).bg(divider_color))
            // Pinned / Quick-Access Space Items
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0) * ui_s)
                    .child(
                        div()
                            .id("pin-ddg")
                            .w_full()
                            .px(px(10.0) * ui_s)
                            .py(px(10.0) * ui_s)
                            .rounded(px(7.0) * ui_s)
                            .bg(surface_bg)
                            .hover(|s| s.bg(btn_hover))
                            .cursor_pointer()
                            .text_size(px(17.0) * ui_s)
                            .text_color(text_white)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.navigate_to("https://duckduckgo.com", cx);
                            }))
                            .child("DuckDuckGo"),
                    )
                    .child(
                        div()
                            .id("pin-github")
                            .w_full()
                            .px(px(10.0) * ui_s)
                            .py(px(10.0) * ui_s)
                            .rounded(px(7.0) * ui_s)
                            .cursor_pointer()
                            .text_size(px(17.0) * ui_s)
                            .text_color(text_muted)
                            .hover(|s| s.bg(btn_hover).text_color(text_white))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.navigate_to("https://github.com", cx);
                            }))
                            .child("GitHub"),
                    ),
            );
        // 2. Full-Bleed WebView2 Viewport
        let body = div().relative().size_full().overflow_hidden().child(
            canvas(
                move |bounds, window, cx| {
                    entity.update(cx, |this, cx| {
                        let viewport_h = window.viewport_size().height;
                        let effective_occluded = this.bottom_occluded.max(px(20.0));
                        let max_bottom =
                            (viewport_h - effective_occluded).max(bounds.origin.y + px(1.0));
                        let clipped_h = bounds
                            .size
                            .height
                            .min(max_bottom - bounds.origin.y)
                            .max(px(1.0));
                        let sf = window.scale_factor();
                        let phys = Bounds {
                            origin: point(
                                px((bounds.origin.x.as_f32() * sf).round()),
                                px((bounds.origin.y.as_f32() * sf).round()),
                            ),
                            size: size(
                                px((bounds.size.width.as_f32() * sf).round().max(1.0)),
                                px((clipped_h.as_f32() * sf).round().max(1.0)),
                            ),
                        };
                        if this.last_bounds != Some(phys) || this.webview.is_none() {
                            this.ensure_webview(window, bounds, cx);
                        }
                    });
                },
                |_, _, _, _| {},
            )
            .size_full(),
        );
        let mut win = MasterWindow::new(body)
            .size(default_sz.width, default_sz.height)
            .sidebar(self.sidebar_open, sidebar)
            .sidebar_width(px(260.0) * ui_s)
            .on_toggle_sidebar(cx.listener(|this, _, _, cx| {
                this.sidebar_open = !this.sidebar_open;
                cx.notify();
            }))
            .origin(self.origin)
            .scale(self.scale)
            .maximized(self.maximized);
        if let Some(ref cb) = self.on_close {
            let cb = cb.clone();
            win = win.on_close(move |ev, w, cx| cb(ev, w, cx));
        }
        if let Some(ref cb) = self.on_minimize {
            let cb = cb.clone();
            win = win.on_minimize(move |ev, w, cx| cb(ev, w, cx));
        }
        if let Some(ref cb) = self.on_maximize {
            let cb = cb.clone();
            win = win.on_maximize(move |ev, w, cx| cb(ev, w, cx));
        }
        if let Some(ref cb) = self.on_drag_start {
            let cb = cb.clone();
            win = win.on_drag_start(move |ev, w, cx| cb(ev, w, cx));
        }
        win
    }
}
