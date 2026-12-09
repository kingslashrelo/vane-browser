use crate::browser::Browser;
use gtk::prelude::*;
use gtk::Application;

pub fn run() -> i32 {
    let app = Application::builder()
        .application_id("app.search-browser.Search")
        .build();

    app.connect_activate(|app| {
        // single window for now; could support multi-window later
        if let Some(win) = app.active_window() {
            win.present();
        } else {
            let _browser = Browser::new(app);
        }
    });

    app.run().into()
}
