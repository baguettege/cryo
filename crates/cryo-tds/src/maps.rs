mod dead_ahead;

pub use self::{
    dead_ahead::DeadAhead,
};

/// A position where a tower can be placed on a `1920x1080` screen.
pub trait Placement {
    /// Returns the screen position of this placement.
    fn position(&self) -> (i32, i32);
}