//! Horizon: native Rust client for Minecraft Java Edition 26.3 gameplay.
#![forbid(unsafe_code)]
// No console window: Blossom Launcher keeps the output in blossom-rust.log.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

/// Identifies this executable as the game for launcher imports. `main` reads it so the
/// linker keeps it; it carries neither an API version nor a per-build id.
static GAME_IDENTITY: [u8; horizon_mod_package::game_identity::MARK.len()] =
    horizon_mod_package::game_identity::MARK;

fn main() {
    horizon_guest_stack::run_main(|| {
        std::hint::black_box(&GAME_IDENTITY);
        horizon_game::set_icon_png(include_bytes!("../../../packaging/icons/blossom-gold.png"));
        horizon_game::main();
    });
}
