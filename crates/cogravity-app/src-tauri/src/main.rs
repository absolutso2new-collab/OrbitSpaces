//! Windows GUI binary entrypoint for CoGravity (suppresses console window in release builds).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cogravity_app_lib::run();
}
