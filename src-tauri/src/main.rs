#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    startup_cleaner_lib::run();
}
