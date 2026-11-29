use anyhow::anyhow;
use gpui::{AssetSource, Result, SharedString};
use rust_embed::RustEmbed;
use std::borrow::Cow;

/// Embedded static assets (icons, brand logo, and launcher media) compiled into the binary.
#[derive(RustEmbed)]
#[folder = "assets"]
pub struct LauncherAssets;

impl AssetSource for LauncherAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }
        Self::get(path)
            .map(|file| Some(file.data))
            .ok_or_else(|| anyhow!("asset not found: {path}"))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Self::iter()
            .filter_map(|asset_path| {
                if asset_path.starts_with(path) {
                    Some(SharedString::from(asset_path.into_owned()))
                } else {
                    None
                }
            })
            .collect())
    }
}
