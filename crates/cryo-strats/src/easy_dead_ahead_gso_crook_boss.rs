use cryo::{
    Result, Game, Strategy, Tower, Difficulty, Map, Modifier, Goal, PlacedTower, UpgradePath,
    duration,
};

/// Farms Easy Dead Ahead using Golden Soldier until triumph.
///
/// Places Crook Boss to get XP for Kingpin.
///
/// This strategy is a temporary addition. It will most likely be removed in the
/// near future.
pub const STRATEGY: Strategy = Strategy {
    name: "easy_dead_ahead_gso_crook_boss",
    loadout: [
        Some(Tower::GoldenSoldier),
        Some(Tower::CrookBoss),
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
    CrookBoss,
    Gso7,
    Gso8,
    Gso9,
    Gso10,
    Gso11,
    Gso12,
    Gso13,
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
            Spot::CrookBoss => Self {
                place: (1073, 295),
                select: (1073, 280),
            },
            Spot::Gso7 => Self {
                place: (803, 72),
                select: (799, 52),
            },
            Spot::Gso8 => Self {
                place: (796, 115),
                select: (790, 95),
            },
            Spot::Gso9 => Self {
                place: (791, 161),
                select: (785, 144),
            },
            Spot::Gso10 => Self {
                place: (787, 208),
                select: (781, 191),
            },
            Spot::Gso11 => Self {
                place: (782, 256),
                select: (778, 241),
            },
            Spot::Gso12 => Self {
                place: (778, 306),
                select: (772, 292),
            },
            Spot::Gso13 => Self {
                place: (774, 357),
                select: (768, 343),
            },
        }
    }
}

fn run(game: &mut Game) -> Result<()> {
    // This is a quick and dirty strategy, so its implementation is not clean. It'll
    // most likely be removed.

    let mut placed: Vec<PlacedTower> = Vec::with_capacity(14);

    for spot in [
        Spot::Gso1,
        Spot::Gso2,
        Spot::Gso3,
        Spot::Gso4,
        Spot::Gso5,
        Spot::Gso6,
        Spot::CrookBoss,
        Spot::Gso7,
        Spot::Gso8,
        Spot::Gso9,
        Spot::Gso10,
        Spot::Gso11,
        Spot::Gso12,
        Spot::Gso13,
    ] {
        if spot != Spot::CrookBoss {
            let mut gso = game.place(Tower::GoldenSoldier, spot, duration!(1 m))?;
            game.upgrade(&mut gso, UpgradePath::Single, duration!(1 m))?;
            game.upgrade(&mut gso, UpgradePath::Single, duration!(1 m))?;
            placed.push(gso);
        } else {
            let cb = game.place(Tower::CrookBoss, spot, duration!(1 m))?;
            placed.push(cb);
        }

    }

    for (i, gso) in placed.iter_mut().enumerate() {
        if i == 6 { continue; } // Skip the Crook Boss.
        game.upgrade(gso, UpgradePath::Single, duration!(1 m))?;
    }

    for gso in placed.iter_mut().rev().take(2) {
        game.upgrade(gso, UpgradePath::Single, duration!(1 m))?;
    }

    Ok(())
}