//! Paragraph layout for the native editor, on parley, and the identity of
//! the fonts it picks so that a platform text system can draw them.

pub mod face;
mod installed;
pub mod outline;
pub mod paper;
pub mod paragraph;
#[cfg(test)]
mod testing;

pub use installed::{InstalledFont, installed_fonts};
pub use parley;
