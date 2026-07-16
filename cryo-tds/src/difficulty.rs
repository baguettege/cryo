use crate::gui::{
    Position,
    lobby::play::survival::{EASY, CASUAL, INTERMEDIATE, MOLTEN, FALLEN, FROST},
};

/// The available survival difficulties in TDS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Casual,
    Intermediate,
    Molten,
    Fallen,
    Frost,
}

impl Position for Difficulty {
    fn position(&self) -> (i32, i32) {
        match self {
            Difficulty::Easy => EASY,
            Difficulty::Casual => CASUAL,
            Difficulty::Intermediate => INTERMEDIATE,
            Difficulty::Molten => MOLTEN,
            Difficulty::Fallen => FALLEN,
            Difficulty::Frost => FROST,
        }
    }
}