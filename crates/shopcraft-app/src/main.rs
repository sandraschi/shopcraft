#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! `shopcraft-app`: Standalone binary entrypoint.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

fn main() -> std::process::ExitCode {
    craft_biz_ui::app::main_with(
        shopcraft_app::default_db(),
        shopcraft_app::open,
        "shop_seed",
    )
}
