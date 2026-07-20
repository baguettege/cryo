use crate::gui::{
    Element,
    map_select::add_modifiers::{
        HIDDEN_ENEMIES, GLASS, EXPLODING_ENEMIES, LIMITATION_MAKES_CREATIVITY, COMMITTED,
        HEALTHY_ENEMIES, SPEEDY_ENEMIES, QUARANTINE, FOG, FLYING_ENEMIES, BROKE, JAILED_TOWERS,
        INFLATION,
    },
};
use std::fmt::{Formatter, Display};

/// The available game modifiers in TDS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Modifier {
    HiddenEnemies,
    Glass,
    ExplodingEnemies,
    LimitationMakesCreativity,
    Committed,
    HealthyEnemies,
    SpeedyEnemies,
    Quarantine,
    Fog,
    FlyingEnemies,
    Broke,
    JailedTowers,
    Inflation,
}

impl Element for Modifier {
    fn position(&self) -> (i32, i32) {
        match self {
            Modifier::HiddenEnemies => HIDDEN_ENEMIES,
            Modifier::Glass => GLASS,
            Modifier::ExplodingEnemies => EXPLODING_ENEMIES,
            Modifier::LimitationMakesCreativity => LIMITATION_MAKES_CREATIVITY,
            Modifier::Committed => COMMITTED,
            Modifier::HealthyEnemies => HEALTHY_ENEMIES,
            Modifier::SpeedyEnemies => SPEEDY_ENEMIES,
            Modifier::Quarantine => QUARANTINE,
            Modifier::Fog => FOG,
            Modifier::FlyingEnemies => FLYING_ENEMIES,
            Modifier::Broke => BROKE,
            Modifier::JailedTowers => JAILED_TOWERS,
            Modifier::Inflation => INFLATION,
        }
    }
}

impl Display for Modifier {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Modifier::HiddenEnemies => "Hidden Enemies",
            Modifier::Glass => "Glass",
            Modifier::ExplodingEnemies => "Exploding Enemies",
            Modifier::LimitationMakesCreativity => "Limitation Makes Creativity",
            Modifier::Committed => "Committed",
            Modifier::HealthyEnemies => "Healthy Enemies",
            Modifier::SpeedyEnemies => "Speedy Enemies",
            Modifier::Quarantine => "Quarantine",
            Modifier::Fog => "Fog",
            Modifier::FlyingEnemies => "Flying Enemies",
            Modifier::Broke => "Broke",
            Modifier::JailedTowers => "Jailed Towers",
            Modifier::Inflation => "Inflation",
        })
    }
}