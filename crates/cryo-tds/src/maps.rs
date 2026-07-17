mod dead_ahead;

pub use self::{
    dead_ahead::DeadAhead,
};

/// A position where a tower can be placed on a `1920x1080` screen.
pub trait Placement {
    /// Returns the screen position of this placement.
    fn position(&self) -> (i32, i32);
}

// Implement for `(i32, i32)` so users can fall back to raw coordinates if no
// mappings exist for their desired map.
impl Placement for (i32, i32) {
    fn position(&self) -> (i32, i32) {
        *self
    }
}