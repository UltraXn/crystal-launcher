use gpui::{rgba, Hsla};

/// CrystalTides Launcher design tokens extracted from Figma (`18:361`, `679:3174`, `526:6121`).
pub struct Theme;

impl Theme {
    // Brand & Accents
    #[allow(dead_code)]
    pub const PRIMARY: u32 = 0x0F766E;
    pub const ACCENT: u32 = 0x2ED4BF;
    pub const LAUNCH_GRAD_START: u32 = 0x53C7C4;
    pub const LAUNCH_GRAD_END: u32 = 0x238B8F;
    pub const LAUNCH_GLOW: u32 = 0x26BFBF;
    pub const VERSION_PILL_BG: u32 = 0x0C0E0D;
    pub const VERSION_PILL_BORDER: u32 = 0x1A524D;

    // Canvases & Surfaces
    pub const BACKGROUND: u32 = 0x090A0D;
    pub const RAIL_BG: u32 = 0x07080A;
    pub const SIDEBAR_BG: u32 = 0x090A0D;
    pub const INPUT_BG: u32 = 0x0D0F14;
    pub const SURFACE_GLASS: u32 = 0x0D1017;
    pub const SURFACE_HOVER: u32 = 0x121620;
    pub const CHANGELOG_GRAD_START: u32 = 0x13151C;
    pub const CHANGELOG_GRAD_END: u32 = 0x07080A;
    pub const CHANGELOG_BTN_BG: u32 = 0x1F2638;
    pub const CHANGELOG_BTN_BORDER: u32 = 0x404D6B;

    // Version Card (Green)
    pub const VERSION_GRAD_START: u32 = 0x142E1F;
    pub const VERSION_GRAD_END: u32 = 0x0A140F;
    pub const VERSION_BORDER: u32 = 0x38734D;
    pub const VERSION_BADGE_BG: u32 = 0x2EA647;
    pub const VERSION_BADGE_TEXT: u32 = 0xE5FFE5;
    pub const VERSION_NUMBER: u32 = 0x61F27A;

    // Promo Banners
    pub const CREATOR_BG: u32 = 0x1F140F;
    pub const CREATOR_BORDER: u32 = 0x593826;
    pub const CREATOR_BADGE_BG: u32 = 0x80471A;
    pub const CREATOR_BADGE_TEXT: u32 = 0xFACC66;

    pub const NEWMODS_BG: u32 = 0x140D12;
    pub const NEWMODS_BORDER: u32 = 0x381F26;
    pub const NEWMODS_BADGE_BG: u32 = 0x731F29;
    pub const NEWMODS_BADGE_TEXT: u32 = 0xFF7380;
    pub const MOD_CARD_1_BG: u32 = 0x1F141A;
    pub const MOD_CARD_2_BG: u32 = 0x1A241F;
    pub const MOD_CARD_3_BG: u32 = 0x241714;
    pub const MOD_CARD_BORDER: u32 = 0x402E38;

    // Borders & Dividers
    pub const BORDER_RAIL: u32 = 0x1A1F2B;
    pub const BORDER_TITLEBAR: u32 = 0x171C25;
    pub const BORDER_SIDEBAR: u32 = 0x191F29;
    pub const BORDER_INPUT: u32 = 0x212633;
    pub const BORDER_CARD: u32 = 0x262E42;
    pub const BORDER_LOW: u32 = 0x121620;
    pub const DIVIDER: u32 = 0x292E40;

    // Presence & Semantic
    pub const STATUS_INGAME: u32 = 0x4ADE80;
    pub const STATUS_LAUNCHER: u32 = 0xBF73FF;
    pub const STATUS_IDLE: u32 = 0xF5A633;
    pub const DANGER: u32 = 0xEF4444;

    // Typography
    pub const TEXT_PRIMARY: u32 = 0xFAFCFF;
    pub const TEXT_CTA: u32 = 0xECE9EA;
    pub const TEXT_SECONDARY: u32 = 0x949EB8;
    pub const TEXT_MUTED: u32 = 0x6B7594;
    pub const TEXT_OFFLINE_NAME: u32 = 0x99A6BD;
    pub const TEXT_OFFLINE_META: u32 = 0x5C6680;
    pub const TEXT_MOD_LABEL: u32 = 0xD9E0F2;

    pub const FONT_FAMILY: &'static str = "Figtree";

    /// Converts an RGB hex value with 0..255 alpha into GPUI `Hsla`.
    pub fn with_alpha(hex: u32, alpha: u8) -> Hsla {
        let value = (hex << 8) | u32::from(alpha);
        rgba(value).into()
    }
}
