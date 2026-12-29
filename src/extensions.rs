//! Independent motion behaviors. The caller owns the clock and input events.
#[cfg(feature = "icon-motion")]
#[path = "../extensions/icon-motion/mod.rs"]
pub mod icon;
#[cfg(feature = "popover-motion")]
#[path = "../extensions/popover-motion/mod.rs"]
pub mod popover;
#[cfg(feature = "reorder")]
#[path = "../extensions/reorder/mod.rs"]
pub mod reorder;
