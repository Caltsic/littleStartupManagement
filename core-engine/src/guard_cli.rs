#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use core_engine::{guard_task, storage};

fn parse_data_dir_arg() -> Option<PathBuf> {
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--data-dir" {
            if let Some(val) = args.next() {
                return Some(PathBuf::from(val));
            }
        }
    }
    None
}

fn main() {
    let override_dir = parse_data_dir_arg();
    let data_dir = storage::resolve_data_dir(override_dir.as_deref());
    let _report = guard_task::run_guard_cycle(&data_dir);
}
