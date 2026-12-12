use crate::config::Config;
use crate::tab::{normalize_input, Tab};
use gtk::glib::Propagation;
use gtk::prelude::*;

use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Entry, Label, ListBox,
    ListBoxRow, Orientation, Paned, PolicyType, ScrolledWindow, Settings as GtkSettings, Stack,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use webkit2gtk::{LoadEvent, WebContext, WebView, WebViewExt};

pub struct Browser {
    pub window: ApplicationWindow,
    tabs: Rc<RefCell<Vec<Tab>>>,
    active: Rc<Cell<usize>>,
    stack: Stack,
    tab_list: ListBox,
    address: Entry,
    status: Label,
    config: Rc<RefCell<Config>>,
    context: WebContext,
    next_id: Rc<Cell<u64>>,
}

impl Browser {
    pub fn new(app: &Application) -> Rc<Self> {
        let config = Rc::new(RefCell::new(Config::load()));
        if config.borrow().dark_mode {
            if let Some(s) = GtkSettings::default() {
                s.set_property("gtk-application-prefer-dark-theme", true);
            }
        }

        let window = ApplicationWindow::builder()
            .application(app)
            .title("Vane")
            .default_width(1180)
            .default_height(780)
            .build();

        let root = GtkBox::new(Orientation::Vertical, 0);
        let toolbar = GtkBox::new(Orientation::Horizontal, 6);
        toolbar.set_margin_start(8);
        toolbar.set_margin_end(8);
        toolbar.set_margin_top(8);
        toolbar.set_margin_bottom(8);

        let back = Button::with_label("←");
        let fwd = Button::with_label("→");
        let reload = Button::with_label("↻");
        let home = Button::with_label("⌂");
        let new_tab_btn = Button::with_label("+");
        let private_btn = Button::with_label("Private");
        let address = Entry::new();
        address.set_hexpand(true);
        address.set_placeholder_text(Some("Type a URL or search…"));
        address.set_activates_default(false);

        toolbar.pack_start(&back, false, false, 0);
        toolbar.pack_start(&fwd, false, false, 0);
        toolbar.pack_start(&reload, false, false, 0);
        toolbar.pack_start(&home, false, false, 0);
        toolbar.pack_start(&address, true, true, 0);
        toolbar.pack_start(&private_btn, false, false, 0);
        toolbar.pack_start(&new_tab_btn, false, false, 0);

        let paned = Paned::new(Orientation::Horizontal);
        paned.set_wide_handle(true);
        paned.set_position(220);

        let sidebar = GtkBox::new(Orientation::Vertical, 6);
        sidebar.set_margin_start(6);
        sidebar.set_margin_end(6);
        sidebar.set_margin_top(6);
        sidebar.set_margin_bottom(6);
        let tabs_label = Label::new(Some("Tabs"));
        tabs_label.set_halign(Align::Start);
        tabs_label.set_margin_start(4);
        tabs_label.set_margin_top(4);
        tabs_label.set_margin_bottom(4);
        let tab_scroll = ScrolledWindow::builder()
            .hscrollbar_policy(PolicyType::Never)
            .vscrollbar_policy(PolicyType::Automatic)
            .vexpand(true)
            .min_content_width(180)
            .build();
        let tab_list = ListBox::new();
        tab_list.set_selection_mode(gtk::SelectionMode::Single);
        tab_scroll.add(&tab_list);

        let side_actions = GtkBox::new(Orientation::Horizontal, 6);
        let close_tab_btn = Button::with_label("Close");
        let bookmark_btn = Button::with_label("★");
        side_actions.pack_start(&close_tab_btn, true, true, 0);
        side_actions.pack_start(&bookmark_btn, false, false, 0);

        sidebar.pack_start(&tabs_label, false, false, 0);
        sidebar.pack_start(&tab_scroll, true, true, 0);
        sidebar.pack_start(&side_actions, false, false, 0);

        let stack = Stack::new();
        stack.set_hexpand(true);
        stack.set_vexpand(true);
        stack.set_transition_type(gtk::StackTransitionType::Crossfade);

        paned.pack1(&sidebar, false, false);
        paned.pack2(&stack, true, false);

        let status = Label::new(Some("Ready"));
        status.set_halign(Align::Start);
        status.set_margin_start(8);
        status.set_margin_end(8);
        status.set_margin_bottom(6);
        status.set_margin_top(4);
        status.set_ellipsize(gdk::pango::EllipsizeMode::End);
        status.set_selectable(false);

        root.pack_start(&toolbar, false, false, 0);
        root.pack_start(&paned, true, true, 0);
        root.pack_start(&status, false, false, 0);
        window.add(&root);

        let context = WebContext::default().unwrap();
        let _ = &config; // filters placeholder

        let browser = Rc::new(Self {
            window,
            tabs: Rc::new(RefCell::new(Vec::new())),
            active: Rc::new(Cell::new(0)),
            stack,
            tab_list,
            address,
            status,
            config,
            context,
            next_id: Rc::new(Cell::new(1)),
        });

        browser.bind_actions(&back, &fwd, &reload, &home, &new_tab_btn, &private_btn, &close_tab_btn, &bookmark_btn);
        browser.restore_or_open();
        browser.window.show_all();
        browser
    }

    fn bind_actions(
        self: &Rc<Self>,
        back: &Button,
        fwd: &Button,
        reload: &Button,
        home: &Button,
        new_tab_btn: &Button,
        private_btn: &Button,
        close_tab_btn: &Button,
        bookmark_btn: &Button,
    ) {
        let b = self.clone();
        back.connect_clicked(move |_| if let Some(t) = b.active_tab() { if t.webview.can_go_back() { t.webview.go_back(); } });
        let b = self.clone();
        fwd.connect_clicked(move |_| if let Some(t) = b.active_tab() { if t.webview.can_go_forward() { t.webview.go_forward(); } });
        let b = self.clone();
        reload.connect_clicked(move |_| if let Some(t) = b.active_tab() { t.webview.reload(); });
        let b = self.clone();
        home.connect_clicked(move |_| {
            let home = b.config.borrow().homepage.clone();
            if let Some(t) = b.active_tab() { t.load(&home); }
        });
        let b = self.clone();
        new_tab_btn.connect_clicked(move |_| { b.new_tab("about:blank", true, false); });
        let b = self.clone();
        private_btn.connect_clicked(move |_| { b.new_tab("about:blank", true, true); });
        let b = self.clone();
        close_tab_btn.connect_clicked(move |_| { b.close_active_tab(); });
        let b = self.clone();
        bookmark_btn.connect_clicked(move |_| { b.bookmark_active(); });

        let b = self.clone();
        self.address.connect_activate(move |entry| {
            let text = entry.text().to_string();
            b.open_input(&text);
        });

        let b = self.clone();
        self.tab_list.connect_row_selected(move |_, row| {
            if let Some(row) = row {
                let idx = row.index();
                if idx >= 0 { b.switch_to(idx as usize); }
            }
        });


        // Keyboard shortcuts
        let b = self.clone();
        let act_new = gtk::gio::SimpleAction::new("new-tab", None);
        act_new.connect_activate(move |_, _| { b.new_tab("about:blank", true, false); });
        self.window.application().unwrap().add_action(&act_new);
        self.window.application().unwrap().set_accels_for_action("app.new-tab", &["<Primary>t"]);

        let b = self.clone();
        let act_close = gtk::gio::SimpleAction::new("close-tab", None);
        act_close.connect_activate(move |_, _| { b.close_active_tab(); });
        self.window.application().unwrap().add_action(&act_close);
        self.window.application().unwrap().set_accels_for_action("app.close-tab", &["<Primary>w"]);

        let b = self.clone();
        let act_reload = gtk::gio::SimpleAction::new("reload", None);
        act_reload.connect_activate(move |_, _| { if let Some(t)=b.active_tab(){ t.webview.reload(); } });
        self.window.application().unwrap().add_action(&act_reload);
        self.window.application().unwrap().set_accels_for_action("app.reload", &["<Primary>r"]);

        let act_focus = gtk::gio::SimpleAction::new("focus-address", None);
        let addr = self.address.clone();
        act_focus.connect_activate(move |_, _| { addr.grab_focus(); addr.select_region(0, -1); });
        self.window.application().unwrap().add_action(&act_focus);
        self.window.application().unwrap().set_accels_for_action("app.focus-address", &["<Primary>l"]);

        let b = self.clone();
        let act_back = gtk::gio::SimpleAction::new("back", None);
        act_back.connect_activate(move |_, _| { if let Some(t)=b.active_tab(){ if t.webview.can_go_back(){ t.webview.go_back(); } } });
        self.window.application().unwrap().add_action(&act_back);
        self.window.application().unwrap().set_accels_for_action("app.back", &["<Alt>Left"]);

        let b = self.clone();
        let act_fwd = gtk::gio::SimpleAction::new("forward", None);
        act_fwd.connect_activate(move |_, _| { if let Some(t)=b.active_tab(){ if t.webview.can_go_forward(){ t.webview.go_forward(); } } });
        self.window.application().unwrap().add_action(&act_fwd);
        self.window.application().unwrap().set_accels_for_action("app.forward", &["<Alt>Right"]);

        let b = self.clone();
        let act_priv = gtk::gio::SimpleAction::new("private-tab", None);
        act_priv.connect_activate(move |_, _| { b.new_tab("about:blank", true, true); });
        self.window.application().unwrap().add_action(&act_priv);
        self.window.application().unwrap().set_accels_for_action("app.private-tab", &["<Primary><Shift>n"]);

        let act_find = gtk::gio::SimpleAction::new("find", None);
        let addr2 = self.address.clone();
        act_find.connect_activate(move |_, _| { addr2.grab_focus(); addr2.select_region(0, -1); });
        self.window.application().unwrap().add_action(&act_find);
        self.window.application().unwrap().set_accels_for_action("app.find", &["<Primary>k"]);

        let act_quit = gtk::gio::SimpleAction::new("quit", None);
        let win = self.window.clone();
        act_quit.connect_activate(move |_, _| { win.close(); });
        self.window.application().unwrap().add_action(&act_quit);
        self.window.application().unwrap().set_accels_for_action("app.quit", &["<Primary>q"]);
        let b = self.clone();
        self.window.connect_delete_event(move |_, _| {
            b.persist_session();
            Propagation::Proceed
        });
    }

    fn restore_or_open(self: &Rc<Self>) {
        let last = self.config.borrow().last_tabs.clone();
        if last.is_empty() {
            self.new_tab("https://duckduckgo.com", true, false);
        } else {
            for url in last {
                self.new_tab(&url, false, false);
            }
            self.switch_to(0);
        }
    }

    fn next_id(&self) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        id
    }

    pub fn new_tab(self: &Rc<Self>, url: &str, switch: bool, is_private: bool) {
        let tab = Tab::new(self.next_id(), &self.context, is_private);
        let idx = self.tabs.borrow().len();
        let widget = tab.webview.clone();
        self.stack.add_named(&widget, &tab.id.to_string());

        let row = Self::make_row(if is_private { "Private Tab" } else { "New Tab" });
        self.tab_list.add(&row);
        self.tab_list.show_all();

        self.attach_tab_signals(&tab);
        widget.show_all();
        self.tabs.borrow_mut().push(tab.clone());

        if switch {
            self.switch_to(idx);
        }
        if url != "about:blank" {
            tab.load(url);
        } else {
            let html = r#"<html><head><meta charset='utf-8'><style>
body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:#111;color:#eaeaea;display:flex;min-height:100vh;align-items:center;justify-content:center}
.box{max-width:560px;padding:32px}h1{margin:0 0 8px;font-size:40px;font-weight:600}p{color:#aaa;line-height:1.5}
.k{margin-top:18px;font-size:13px;color:#888}code{background:#222;padding:2px 6px;border-radius:4px;color:#ddd}
</style></head><body><div class='box'><h1>Vane</h1><p>A minimal, portable browser. Type a URL or search in the address bar.</p>
<div class='k'><code>Ctrl+L</code> address · <code>Ctrl+T</code> new tab · <code>Ctrl+Shift+N</code> private tab</div></div></body></html>"#;
            tab.webview.load_html(html, Some("about:blank"));
            self.address.set_text("");
        }
        self.update_window_title();
    }

    fn attach_tab_signals(self: &Rc<Self>, tab: &Tab) {
        let b = self.clone();
        let tab_id = tab.id;
        tab.webview.connect_load_changed(move |wv, ev| {
            b.on_load_changed(tab_id, wv, ev);
        });

        let b = self.clone();
        tab.webview.connect_load_failed(move |_, _, uri, err| {
            b.status.set_text(&format!("Failed to load {} ({})", uri, err));
            true
        });

        let b = self.clone();
        let tab_id = tab.id;
        tab.webview.connect_notify_local(Some("title"), move |_, _| {
            b.sync_tab_row(tab_id);
            b.update_window_title();
        });

        let b = self.clone();
        let tab_id = tab.id;
        tab.webview.connect_notify_local(Some("uri"), move |_, _| {
            b.sync_tab_row(tab_id);
            b.sync_address_if_active(tab_id);
        });
    }

    fn on_load_changed(&self, tab_id: u64, wv: &WebView, ev: LoadEvent) {
        match ev {
            LoadEvent::Started => self.status.set_text("Loading…"),
            LoadEvent::Committed => {
                if let Some(u) = wv.uri() { self.status.set_text(&format!("Loading {}", u)); }
            }
            LoadEvent::Finished => {
                self.status.set_text("Done");
                let title = wv.title().map(|s| s.to_string()).unwrap_or_else(|| "Untitled".into());
                let url = wv.uri().map(|s| s.to_string()).unwrap_or_default();
                let is_private = self.tabs.borrow().iter().find(|t| t.id == tab_id).map(|t| t.is_private).unwrap_or(false);
                if !is_private {
                    self.config.borrow_mut().add_history(title, url);
                    self.config.borrow().save();
                }
                self.sync_tab_row(tab_id);
                self.sync_address_if_active(tab_id);
                self.update_window_title();
            }
            _ => {}
        }
    }

    fn tab_index_by_id(&self, id: u64) -> Option<usize> {
        self.tabs.borrow().iter().position(|t| t.id == id)
    }

    fn sync_tab_row(&self, tab_id: u64) {
        let Some(idx) = self.tab_index_by_id(tab_id) else { return };
        let tabs = self.tabs.borrow();
        let Some(tab) = tabs.get(idx) else { return };
        let mut title = tab.title.borrow().clone();
        if tab.is_private { title = format!("🕶 {}", title); }
        drop(tabs);
        if let Some(row) = self.tab_list.row_at_index(idx as i32) {
            if let Some(child) = row.child() {
                if let Ok(label) = child.downcast::<Label>() {
                    label.set_text(&ellipsize(&title, 28));
                    label.set_tooltip_text(Some(&title));
                }
            }
        }
    }

    fn sync_address_if_active(&self, tab_id: u64) {
        let Some(idx) = self.tab_index_by_id(tab_id) else { return };
        if idx != self.active.get() { return; }
        let tabs = self.tabs.borrow();
        if let Some(tab) = tabs.get(idx) {
            self.address.set_text(&tab.url.borrow());
        }
    }

    fn make_row(title: &str) -> ListBoxRow {
        let row = ListBoxRow::new();
        let label = Label::new(Some(&ellipsize(title, 28)));
        label.set_halign(Align::Start);
        label.set_margin_start(8);
        label.set_margin_end(8);
        label.set_margin_top(6);
        label.set_margin_bottom(6);
        row.add(&label);
        row
    }

    fn switch_to(&self, idx: usize) {
        let tabs = self.tabs.borrow();
        if idx >= tabs.len() { return; }
        let tab = &tabs[idx];
        self.active.set(idx);
        self.stack.set_visible_child(&tab.webview);
        self.address.set_text(&tab.url.borrow());
        if let Some(row) = self.tab_list.row_at_index(idx as i32) {
            self.tab_list.select_row(Some(&row));
        }
        drop(tabs);
        self.update_window_title();
    }

    fn active_tab(&self) -> Option<Tab> {
        let tabs = self.tabs.borrow();
        tabs.get(self.active.get()).cloned()
    }

    fn open_input(&self, text: &str) {
        let target = normalize_input(text);
        if let Some(tab) = self.active_tab() {
            tab.webview.load_uri(&target);
        }
    }

    fn close_active_tab(self: &Rc<Self>) {
        let idx = self.active.get();
        let len = self.tabs.borrow().len();
        if len == 0 { return; }
        if len == 1 {
            if let Some(tab) = self.active_tab() {
                tab.load("about:blank");
                *tab.title.borrow_mut() = "New Tab".into();
                self.sync_tab_row(tab.id);
                self.update_window_title();
            }
            return;
        }
        let tab_id = { self.tabs.borrow()[idx].id };
        self.stack.remove(&self.tabs.borrow()[idx].webview);
        if let Some(row) = self.tab_list.row_at_index(idx as i32) {
            self.tab_list.remove(&row);
        }
        self.tabs.borrow_mut().remove(idx);
        let next = idx.saturating_sub(1).min(self.tabs.borrow().len().saturating_sub(1));
        let _ = tab_id;
        self.switch_to(next);
    }

    fn bookmark_active(&self) {
        let Some(tab) = self.active_tab() else { return };
        let url = tab.url.borrow().clone();
        let title = tab.title.borrow().clone();
        if url.is_empty() || url == "about:blank" { return; }
        let mut cfg = self.config.borrow_mut();
        if !cfg.bookmarks.iter().any(|b| b.url == url) {
            cfg.bookmarks.push(crate::config::Bookmark { title, url: url.clone() });
            cfg.save();
            self.status.set_text(&format!("Bookmarked {}", url));
        } else {
            self.status.set_text("Already bookmarked");
        }
    }

    fn update_window_title(&self) {
        if let Some(tab) = self.active_tab() {
            let t = tab.title.borrow();
            self.window.set_title(&format!("{} — Vane", t));
        } else {
            self.window.set_title("Vane");
        }
    }

    fn persist_session(&self) {
        let mut cfg = self.config.borrow_mut();
        cfg.last_tabs = self.tabs.borrow().iter()
            .filter(|t| !t.is_private)
            .map(|t| t.url.borrow().clone())
            .filter(|u| !u.is_empty())
            .collect();
        cfg.save();
    }
}

fn ellipsize(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max { return s.to_string(); }
    let mut out: String = chars.into_iter().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}
