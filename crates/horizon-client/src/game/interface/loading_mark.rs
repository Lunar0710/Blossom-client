// game-module-cfg: feature = "horizon-extras"
//! The loading picture's background; the flower itself is `level_loading::flower`.

use horizon_client::level_loading::LogoFill;
use mod_api::LoadingOverlayStyle;

/// Blossom Rust's near black, a little warm, as ARGB.
const NIGHT: u32 = 0xFF0F_0C07;

/// Colours the overlay's background (black stays when the Monochrome Logo option is on).
pub(in crate::game) fn brand(style: &mut LoadingOverlayStyle, dark: bool) -> [LogoFill; 0] {
    if !dark {
        style.background = NIGHT;
    }
    []
}
