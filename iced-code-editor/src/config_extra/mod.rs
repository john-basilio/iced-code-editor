//! Feature `config-extra` adds several new options for customizing your [`iced_code_editor::CodeEditor`]
//! This feature uses the original values used internally in this crate as the default.

use std::default::Default;

/// The core of `config-extra` feature. This lets you easily configure a lot of things that aren't normally exposed within the base crate.
/// 
/// The [`Default`] trait tries to preserve the existing values for affected components so disabling and enabling this feature won't cause major issues, and you can style only what you need here,
/// 
/// ```
/// Self {
///     editor: CodeEditor::new("", "rust").with_config(ConfigExtra::default()),
/// }
/// ```
#[cfg(feature = "config-extra")]
#[derive(Debug, Clone, Copy)]
pub struct ConfigExtra {
    /// Config for the vertical and horizontal scrollbar.
    pub scrollbar: ScrollbarConfig,
}

#[cfg(feature = "config-extra")]
impl Default for ConfigExtra {
    fn default() -> Self {
        Self { 
            scrollbar: ScrollbarConfig::default(),
        }
    }
}

/// The scrollbar of the editor
#[cfg(feature = "config-extra")]
#[derive(Debug, Clone, Copy)]
pub struct ScrollbarConfig {
    /// Rail width in pixels of the canvas editor's scrollbars (the area that takes
    /// the mouse).
    pub scrollbar_width: f32,
    /// Width in pixels of the scroller (thumb) inside the rail.
    pub scroller_width: f32,
    /// Space in pixels between the scrollbar and the editor's edge.
    pub scrollbar_margin: f32,

    /// Height in pixels of the scroller (thumb) inside the rail.
    pub horizontal_bar_height: f32,

    /// ScrollBar's active multiplier.
    pub active_alpha_multiplier: f32,
    /// ScrollBar's hover multiplier.
    pub hovered_alpha_multiplier: f32,

    /// Corner radius (rounding) of the scroller.
    pub scroller_radius: f32,
}

#[cfg(feature = "config-extra")]
impl Default for ScrollbarConfig {
    fn default() -> Self {
        let original_alpha_mult:f32 = 1.0 / 0.6;
        Self { 
            scrollbar_width: 8.0,
            scroller_width: 6.0,
            scrollbar_margin: 2.0,
            horizontal_bar_height: 12.0,
            active_alpha_multiplier: original_alpha_mult,
            hovered_alpha_multiplier: original_alpha_mult,
            scroller_radius: 8.0,
        }
    }
}

//#[cfg(not(feature = "config-extra"))]
//#[cfg(feature = "config-extra")]
