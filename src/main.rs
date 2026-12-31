#![cfg_attr(not(test), windows_subsystem = "windows")]
mod care;
mod genome;
mod platform;
mod progress;
mod save;
mod sprite;
fn main() {
    platform::run()
}
