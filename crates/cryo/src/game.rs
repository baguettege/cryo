use crate::{Result, LoadoutSlot, Button, Key, Placement, key, mouse, sleep};
use std::{marker::PhantomData, collections::HashSet};

/// Tracks the state of the current match for safe tower automation.
///
/// Usage of this should always be in a match that has begun.
#[derive(Debug)]
pub struct Game<P> {
    occupied: HashSet<(i32, i32)>,
    selected: Option<(i32, i32)>,
    _marker: PhantomData<P>,
}

impl<P: Placement> Game<P> {
    /// Creates a new [`Game`] with no placed towers.
    pub fn new() -> Self {
        Self {
            occupied: HashSet::new(),
            selected: None,
            _marker: PhantomData,
        }
    }

    /// Places a tower from the specified loadout slot at the given placement.
    ///
    /// Returns a handle to the placed tower, with the tower selected in-game.
    ///
    /// # Panics
    ///
    /// Panics if the placement is already occupied.
    pub fn place(&mut self, slot: LoadoutSlot, placement: P) -> Result<Tower<P>> {
        let position = placement.position();

        if !self.occupied.insert(position) {
            let (x, y) = position;
            panic!("placement already occupied: ({x}, {y})");
        }

        let key = match slot {
            LoadoutSlot::One => Key::One,
            LoadoutSlot::Two => Key::Two,
            LoadoutSlot::Three => Key::Three,
            LoadoutSlot::Four => Key::Four,
            LoadoutSlot::Five => Key::Five,
        };

        key!(press key)?;
        sleep!(200 ms);
        mouse!(click Button::Left, at position)?;
        sleep!(500 ms);

        self.selected = Some(position);
        Ok(Tower { position, _marker: PhantomData })
    }

    /// Selects the specified tower in-game.
    pub fn select(&mut self, tower: &Tower<P>) -> Result<()> {
        assert!(self.occupied.contains(&tower.position));

        mouse!(click Button::Left, at tower.position)?;
        sleep!(500 ms);
        self.selected = Some(tower.position);

        Ok(())
    }

    /// Upgrades the specified tower once.
    ///
    /// # Panics
    ///
    /// Panics if `tower` is not selected in-game.
    pub fn upgrade(&mut self, tower: &Tower<P>) -> Result<()> {
        // Take `&mut self` as all operations semantically mutate the game's state.

        assert!(
            self.selected.is_some_and(|position| position == tower.position),
            "tower at ({}, {}) is not selected", tower.position.0, tower.position.1,
        );

        key!(press Key::E)?;
        sleep!(200 ms);
        Ok(())
    }

    /// Sells the specified tower.
    ///
    /// # Panics
    ///
    /// Panics if `tower` is not selected in-game.
    pub fn sell(&mut self, tower: Tower<P>) -> Result<()> {
        assert!(
            self.selected.is_some_and(|position| position == tower.position),
            "tower at ({}, {}) is not selected", tower.position.0, tower.position.1,
        );

        key!(press Key::X)?;
        self.occupied.remove(&tower.position);
        self.selected = None;

        Ok(())
    }
}

/// A tower that has been placed in the current match.
#[derive(Debug)]
pub struct Tower<P> {
    position: (i32, i32),
    _marker: PhantomData<P>,
}