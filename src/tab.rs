use gtk::glib;
use gtk::prelude::WidgetExt;
use webkit2gtk::{HardwareAccelerationPolicy, SettingsExt, WebContext, WebView, WebViewExt};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
pub struct Tab {
    pub id: u64,
    pub webview: WebView,
    pub title: Rc<RefCell<String>>,
    pub url: Rc<RefCell<String>>,
    pub is_private: bool,
}

impl Tab {
    pub fn new(id: u64, context: &WebContext, is_private: bool) -> Self {
        let webview = if is_private {
            let ctx = WebContext::new_ephemeral();
            WebView::with_context(&ctx)
        } else {
            WebView::with_context(context)
        };
        if let Some(settings) = WebViewExt::settings(&webview) {
            settings.set_enable_developer_extras(true);
            settings.set_enable_smooth_scrolling(true);
            settings.set_enable_back_forward_navigation_gestures(true);
            settings.set_javascript_can_open_windows_automatically(false);
            settings.set_enable_media_stream(true);
            settings.set_enable_mediasource(true);
            settings.set_enable_html5_database(true);
            settings.set_enable_html5_local_storage(true);
            settings.set_hardware_acceleration_policy(HardwareAccelerationPolicy::Always);
        }
        webview.set_vexpand(true);
        webview.set_hexpand(true);
        let title = Rc::new(RefCell::new("New Tab".to_string()));
        let url = Rc::new(RefCell::new("about:blank".to_string()));

        {
            let title = title.clone();
            webview.connect_title_notify(move |wv| {
                if let Some(t) = wv.title() {
                    *title.borrow_mut() = t.to_string();
                }
            });
        }
        {
            let url = url.clone();
            webview.connect_uri_notify(move |wv| {
                if let Some(u) = wv.uri() {
                    *url.borrow_mut() = u.to_string();
                }
            });
        }

        Self { id, webview, title, url, is_private }
    }

    pub fn load(&self, input: &str) {
        let target = normalize_input(input);
        if target == "about:blank" {
            let html = "<html><body style='margin:0;background:#111;color:#eee;font-family:system-ui'></body></html>";
            self.webview.load_html(html, Some("about:blank"));
            return;
        }
        self.webview.load_uri(&target);
    }
}

pub fn normalize_input(input: &str) -> String {
    let s = input.trim();
    if s.is_empty() {
        return "about:blank".to_string();
    }
    if s == "about:blank" {
        return s.to_string();
    }
    let looks_like_url = s.starts_with("http://")
        || s.starts_with("https://")
        || s.starts_with("file://")
        || s.starts_with("about:");
    if looks_like_url {
        return s.to_string();
    }
    let host_like = s.contains('.') || s.starts_with("localhost") || s.contains(':');
    let has_space = s.contains(' ');
    if has_space || !host_like {
        let q = glib::uri_escape_string(s, None::<&str>, true);
        return format!("https://duckduckgo.com/?q={}", q);
    }
    format!("https://{}", s)
}
