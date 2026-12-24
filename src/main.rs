#![cfg_attr(not(test), windows_subsystem = "windows")]
mod care;
mod platform;
mod save;
mod sprite;
fn main() {
    platform::run()
}
