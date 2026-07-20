use cryo::{
    Result, Game, Strategy, Tower, Difficulty, Map, Modifier, Goal, PlacedTower, UpgradePath,
    duration,
};

/// Farms Easy Dead Ahead using Golden Soldier until triumph.
pub const STRATEGY: Strategy = Strategy {
    name: "easy_dead_ahead_gso",
    loadout: [
        Some(Tower::GoldenSoldier),
        None,
        None,
        None,
        None,
    ],
    difficulty: Difficulty::Easy,
    map: Map::DeadAhead,
    modifiers: &[
        Modifier::HiddenEnemies,
        Modifier::Glass,
        Modifier::ExplodingEnemies,
        Modifier::LimitationMakesCreativity,
        Modifier::Committed,
        Modifier::Fog,
        Modifier::FlyingEnemies,
    ],
    goal: Goal::Triumph,
    run,
    match_end_timeout: duration!(1 m),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Spot {
    Gso1,
    Gso2,
    Gso3,
    Gso4,
    Gso5,
    Gso6,
    Gso7,
    Gso8,
    Gso9,
    Gso10,
    Gso11,
    Gso12,
    Gso13,
    Gso14,
}

impl From<Spot> for cryo::Spot {
    fn from(spot: Spot) -> Self {
        match spot {
            Spot::Gso1 => Self {
                place: (1059, 15),
                select: (1061, 5),
            },
            Spot::Gso2 => Self {
                place: (1060, 59),
                select: (1062, 41),
            },
            Spot::Gso3 => Self {
                place: (1061, 105),
                select: (1061, 88),
            },
            Spot::Gso4 => Self {
                place: (1064, 151),
                select: (1066, 133),
            },
            Spot::Gso5 => Self {
                place: (1067, 198),
                select: (1069, 181),
            },
            Spot::Gso6 => Self {
                place: (1069, 245),
                select: (1071, 229),
            },
            Spot::Gso7 => Self {
                place: (1073, 295),
                select: (1073, 280),
            },
            Spot::Gso8 => Self {
                place: (803, 72),
                select: (799, 52),
            },
            Spot::Gso9 => Self {
                place: (796, 115),
                select: (790, 95),
            },
            Spot::Gso10 => Self {
                place: (791, 161),
                select: (785, 144),
            },
            Spot::Gso11 => Self {
                place: (787, 208),
                select: (781, 191),
            },
            Spot::Gso12 => Self {
                place: (782, 256),
                select: (778, 241),
            },
            Spot::Gso13 => Self {
                place: (778, 306),
                select: (772, 292),
            },
            Spot::Gso14 => Self {
                place: (774, 357),
                select: (768, 343),
            },
        }
    }
}

fn run(game: &mut Game) -> Result<()> {
    let mut placed: Vec<PlacedTower> = Vec::with_capacity(14);

    for spot in [
        Spot::Gso1,
        Spot::Gso2,
        Spot::Gso3,
        Spot::Gso4,
        Spot::Gso5,
        Spot::Gso6,
        Spot::Gso7,
        Spot::Gso8,
        Spot::Gso9,
        Spot::Gso10,
        Spot::Gso11,
        Spot::Gso12,
        Spot::Gso13,
        Spot::Gso14,
    ] {
        let mut gso = game.place(Tower::GoldenSoldier, spot, duration!(1 m))?;
        game.upgrade(&mut gso, UpgradePath::Single, duration!(1 m))?;
        game.upgrade(&mut gso, UpgradePath::Single, duration!(1 m))?;
        placed.push(gso);
    }

    for gso in placed.iter_mut() {
        game.upgrade(gso, UpgradePath::Single, duration!(1 m))?;
    }

    for gso in placed.iter_mut().rev().take(2) {
        game.upgrade(gso, UpgradePath::Single, duration!(1 m))?;
    }

    Ok(())
}