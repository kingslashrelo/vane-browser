mod app;
mod browser;
mod config;
mod tab;

fn main() {
    let code = app::run();
    std::process::exit(code);
}
