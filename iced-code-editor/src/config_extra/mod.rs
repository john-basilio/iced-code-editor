//! Feature `config-extra` adds several new options for customizing your [`iced_code_editor::CodeEditor`]

use std::default::Default;

/// The core of `config-extra` feature. This lets you easily configure a lot of things that aren't normally exposed within the base crate.
/// 
/// The [`Default`] trait tries to preserve the existing values for affected components so disabling and enabling this feature won't cause major issues, and you can style only what you need here,
/// 
/// todo: Add an example here.
#[cfg(feature = "config-extra")]
pub struct ConfigExtra {
    /// Test item
    pub test_item: i32,
}

#[cfg(feature = "config-extra")]
impl Default for ConfigExtra {
    fn default() -> Self {
        Self { 
            test_item: 21, 
        }
    }
}