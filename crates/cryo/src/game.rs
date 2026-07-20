use crate::{
    Result, Monitor, Tower, Button, Key, UpgradePath, wait_for_cash, read_upgrade_cost, key,
    mouse, sleep, duration, bail, info,
};
use std::{fmt::{Formatter, Display}, collections::HashSet, time::Duration};

/// The spot that a tower is placed at on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Spot {
    /// The coordinates at which the tower is placed at.
    pub place: (i32, i32),
    /// The coordinates at which a tower is selected at.
    ///
    /// This is different from `place` since a placed tower's clickable area does
    /// not always align with where it was placed.
    pub select: (i32, i32),
}

impl Display for Spot {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{{place=({}, {}), select=({}, {})}}",
            self.place.0,
            self.place.1,
            self.select.0,
            self.select.1,
        )
    }
}

/// A tower that has been placed in the current match.
#[derive(Debug)]
pub struct PlacedTower {
    tower: Tower,
    spot: Spot,
    level: u8,
}

impl Display for PlacedTower {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "level {} {} at {}", self.level, self.tower, self.spot)
    }
}

/// The maximum time allowed to read an upgrade cost from the GUI.
const UPGRADE_COST_READ_TIMEOUT: Duration = duration!(30 s);

/// Tracks the state of the current match for safe tower automation.
///
/// Assumes that no external action places, sells, or deselects towers outside of
/// this [`Game`]'s own methods.
#[derive(Debug)]
pub struct Game {
    monitor: Monitor,
    loadout: [Option<Tower>; 5],
    inflation: bool,
    occupied: HashSet<Spot>,
    selected: Option<Spot>,
}

impl Game {
    /// Creates a new [`Game`] with the given loadout and no placed towers.
    ///
    /// `inflation` determines whether the Inflation modifier is active. When enabled,
    /// upgrade costs are adjusted to account for the modifier.
    ///
    /// # Panics
    ///
    /// Panics if `loadout` contains the same tower more than once.
    pub fn new(monitor: Monitor, loadout: [Option<Tower>; 5], inflation: bool) -> Self {
        let mut seen = HashSet::new();
        for tower in loadout.iter().flatten() {
            assert!(seen.insert(*tower), "duplicate tower: {tower}");
        }

        Self {
            monitor,
            loadout,
            inflation,
            occupied: HashSet::new(),
            selected: None,
        }
    }

    /// Places `tower` at `spot`, waiting up to `timeout` to afford it.
    ///
    /// It is recommended to make an `enum` which implements `Into<Spot>` rather
    /// than using raw [`Spot`]s to make strategy development more maintainable.
    ///
    /// # Panics
    ///
    /// Panics if `spot` is already occupied, or if `tower` is not present in this
    /// game's loadout.
    pub fn place(&mut self, tower: Tower, spot: impl Into<Spot>, timeout: Duration) -> Result<PlacedTower> {
        let spot = spot.into();

        if !self.occupied.insert(spot) {
            panic!("spot already occupied: {spot}");
        }

        let key = if let Some(index) = self
            .loadout
            .iter()
            .position(|t| *t == Some(tower))
        {
            match index {
                0 => Key::One,
                1 => Key::Two,
                2 => Key::Three,
                3 => Key::Four,
                4 => Key::Five,
                _ => unreachable!(),
            }
        } else {
            panic!("loadout does not have {tower}");
        };

        let cost = if self.inflation {
            tower.base_cost().strict_mul(3).div_ceil(2)
        } else {
            tower.base_cost()
        };
        if !wait_for_cash(&self.monitor, timeout, cost)? {
            bail!(
                "could not afford to place {tower} (${cost}) after {:.2}s",
                timeout.as_secs_f64(),
            );
        }

        key!(press key)?;
        sleep!(100 ms);
        mouse!(click Button::Left, at spot.place)?;
        sleep!(500 ms);

        self.selected = Some(spot);
        info!("placed {tower} at {spot}");
        Ok(PlacedTower { tower, spot, level: 0 })
    }

    /// Selects `tower` in-game, if not already selected.
    ///
    /// # Panics
    ///
    /// Panics if `tower`'s spot is not occupied. This should only occur if multiple
    /// [`Game`]s are misused at once.
    pub fn select(&mut self, tower: &PlacedTower) -> Result<()> {
        assert!(self.occupied.contains(&tower.spot));

        mouse!(click Button::Left, at tower.spot.select)?;
        sleep!(500 ms);
        self.selected = Some(tower.spot);

        Ok(())
    }

    /// Upgrades `tower` once, waiting up to `timeout` to afford it.
    ///
    /// The specified tower will be selected before upgrading it, if it is not already
    /// selected in-game.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// - `tower` is already at its maximum level
    /// - `path` is [`UpgradePath::Top`] or [`UpgradePath::Bottom`] but the tower has
    ///   only one upgrade path
    /// - `path` is [`UpgradePath::Single`] but the tower has two upgrade paths and
    ///   has reached level 3 or higher.
    ///
    /// # Errors
    ///
    /// Returns an error if reading the upgrade cost fails, or if `timeout` elapses
    /// before enough cash is available.
    pub fn upgrade(
        &mut self,
        tower: &mut PlacedTower,
        path: UpgradePath,
        timeout: Duration,
    ) -> Result<()> {
        // Validate the upgrade.
        if tower.level >= tower.tower.max_level() {
            panic!("cannot upgrade {tower}: already at max level ({})", tower.level);
        }

        let upgrade_paths = tower.tower.upgrade_paths();
        assert!(
            upgrade_paths == 1 || upgrade_paths == 2,
            "invalid upgrade path count {} for {}",
            upgrade_paths,
            tower.tower,
        );

        match (upgrade_paths, path) {
            (1, UpgradePath::Top | UpgradePath::Bottom) => {
                panic!(
                    "invalid upgrade path {} for {}: tower has only one upgrade path",
                    path,
                    tower.tower,
                );
            }
            // Note that `3` is used because the only two towers currently, Juggernaut
            // and Kingpin both get two upgrade paths at level 3, but this is not guaranteed
            // to stay the same.
            (2, UpgradePath::Single) if tower.level >= 3 => {
                panic!(
                    "invalid upgrade path {} for {} at level {}: two-path towers require top or bottom paths after level 2",
                    path,
                    tower.tower,
                    tower.level,
                );
            }
            _ => {}
        }

        // The actual logic.
        if self.selected != Some(tower.spot) {
            self.select(tower)?;
            sleep!(500 ms);
        }

        let upgrade_cost = read_upgrade_cost(&self.monitor, UPGRADE_COST_READ_TIMEOUT, path)?;
        if !wait_for_cash(&self.monitor, timeout, upgrade_cost)? {
            bail!(
                "could not afford upgrade for {tower} (${upgrade_cost}) after {:.2}s",
                timeout.as_secs_f64(),
            );
        }

        let key = match path {
            UpgradePath::Single | UpgradePath::Top => Key::E,
            UpgradePath::Bottom => Key::Z,
        };
        key!(press key)?;
        sleep!(500 ms);

        tower.level += 1;
        info!("upgraded {} at {} on path {} to level {}", tower.tower, tower.spot, path, tower.level);

        Ok(())
    }

    /// Sells `tower`, freeing its spot.
    ///
    /// The specified tower will be selected before selling it, if it is not already
    /// selected in-game.
    pub fn sell(&mut self, tower: PlacedTower) -> Result<()> {
        if self.selected != Some(tower.spot) {
            self.select(&tower)?;
            sleep!(500 ms);
        }

        key!(press Key::X)?;
        sleep!(200 ms);

        self.occupied.remove(&tower.spot);
        self.selected = None;

        info!("sold {tower}");
        Ok(())
    }
}