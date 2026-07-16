use crate::gui::{
    Position,
    map_select::add_modifiers::{
        HIDDEN_ENEMIES, GLASS, EXPLODING_ENEMIES, LIMITATION_MAKES_CREATIVITY, COMMITTED,
        HEALTHY_ENEMIES, SPEEDY_ENEMIES, QUARANTINE, FOG, FLYING_ENEMIES, BROKE, JAILED_TOWERS,
        INFLATION,
    },
};

/// The available game modifiers in TDS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl Position for Modifier {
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