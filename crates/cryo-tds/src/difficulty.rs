use crate::gui::{
    Element,
    lobby::play::survival::{EASY, CASUAL, INTERMEDIATE, MOLTEN, FALLEN, FROST},
};
use std::fmt::{Formatter, Display};

/// The available survival difficulties in TDS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Difficulty {
    Easy,
    Casual,
    Intermediate,
    Molten,
    Fallen,
    Frost,
}

impl Element for Difficulty {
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

impl Display for Difficulty {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Difficulty::Easy => "Easy",
            Difficulty::Casual => "Casual",
            Difficulty::Intermediate => "Intermediate",
            Difficulty::Molten => "Molten",
            Difficulty::Fallen => "Fallen",
            Difficulty::Frost => "Frost",
        })
    }
}