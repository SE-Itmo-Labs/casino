mod app;
mod game;
mod storage;
mod ui;

fn main() {
    leptos::mount::mount_to_body(ui::App);
}
