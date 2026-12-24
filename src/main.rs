#![cfg_attr(not(test), windows_subsystem = "windows")]
mod platform;
mod sprite;
fn main() {
    platform::run()
}
