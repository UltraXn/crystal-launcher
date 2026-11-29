use gpui::{rgba, Hsla};

/// CrystalTides Launcher design tokens extracted from Figma (`18:361` & `679:3174`).
pub struct Theme;

impl Theme {
    // Brand & Accents
    pub const PRIMARY: u32 = 0x0F766E;
    pub const ACCENT: u32 = 0x2ED4BF;
    pub const BACKGROUND: u32 = 0x06070B;
    pub const BACKGROUND_ALT: u32 = 0x0B2C29;

    // Surfaces & Borders
    pub const RAIL_BG: u32 = 0x07080A;
    pub const SIDEBAR_BG: u32 = 0x050307;
    pub const SURFACE_GLASS: u32 = 0x0D1017;
    pub const SURFACE_HOVER: u32 = 0x121620;
    pub const BORDER_RAIL: u32 = 0x1A1F2B;
    pub const BORDER_LOW: u32 = 0x1E293B;
    pub const BORDER_CARD: u32 = 0x242B3B;
    pub const DIVIDER: u32 = 0x292E40;

    // Semantic & Feedback
    pub const SUCCESS: u32 = 0x10B981;
    pub const WARNING: u32 = 0xF59E0B;
    pub const DANGER: u32 = 0xEF4444;

    // Typography
    pub const TEXT_PRIMARY: u32 = 0xF3F4F6;
    pub const TEXT_SECONDARY: u32 = 0x808CA6;
    pub const TEXT_MUTED: u32 = 0x73809E;

    pub const FONT_FAMILY: &'static str = "Figtree";

    /// Converts an RGB hex value with 0..255 alpha into GPUI `Hsla`.
    pub fn with_alpha(hex: u32, alpha: u8) -> Hsla {
        let value = (hex << 8) | u32::from(alpha);
        rgba(value).into()
    }
}
