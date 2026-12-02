mod cache;
mod detector;
mod highlighter;
mod palette;

pub(crate) use cache::Cache;
pub use detector::Language;
#[cfg(test)]
pub(crate) use highlighter::analyze;
pub use highlighter::{Kind, Span};
pub use palette::color;
