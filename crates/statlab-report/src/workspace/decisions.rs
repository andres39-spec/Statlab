//! The drawings of the workspace's decisions tools.

use crate::charts::shapes::Drawing;
use statlab_data::json::Js;

/// A decisions tool's drawing, or `None` for a tool with none.
pub fn draw(_kind: &str, _data: &Js, _lang: &str) -> Option<Drawing> {
    None
}
