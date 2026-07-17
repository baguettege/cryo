use crate::{
    Result, Modifier, Map, Button, Scroll, Key, mouse, key, sleep, info,
    gui::{Element, map_select::{self, READY, ADD_MODIFIERS}},
};

/// Selects the specified modifiers for a match. This assumes the player is
/// currently in the survival map selection lobby, with no menu open, and
/// no modifiers selected.
pub fn select_modifiers(modifiers: &[Modifier]) -> Result<()> {
    use map_select::add_modifiers::VOTE_FOR_MODIFIERS;

    info!(
        "selecting modifiers: {}",
        modifiers
            .iter()
            .map(Modifier::to_string)
            .collect::<Vec<_>>()
            .join(", "),
    );

    mouse!(click Button::Left, at ADD_MODIFIERS)?;
    sleep!(500 ms);

    for modifier in modifiers {
        if *modifier == Modifier::Inflation {
            mouse!(move to modifier.position())?;
            sleep!(200 ms);
            mouse!(scroll Scroll::Down, by 50)?;
            sleep!(200 ms);
            mouse!(click Button::Left)?;
            sleep!(200 ms);
            mouse!(scroll Scroll::Up, by 50)?;
        } else {
            mouse!(click Button::Left, at modifier.position())?;
        }

        sleep!(200 ms);
    }

    mouse!(click Button::Left, at VOTE_FOR_MODIFIERS)?;
    Ok(())
}

/// Selects the specified map. This assumes the player is currently in the survival
/// map selection lobby, at spawn, with the camera calibrated.
///
/// Returns immediately after readying up. It does not wait for the map to load in.
///
/// Note that if the map is already in the random rotation, and it is not in the
/// first slot, the map will **not** be picked. This is entirely random and will
/// most likely result in a lost match.
pub fn select_map(map: Map) -> Result<()> {
    use map_select::override_map::{SEARCH_BAR, MAP_SELECT_BOX};

    info!("selecting map: {map}");

    // Wedge the player into the right corner in the middle of the two leaderboards.
    key!(hold Key::W, for 400 ms)?;
    sleep!(200 ms);
    key!(hold Key::A, for 3 s)?;
    sleep!(200 ms);
    key!(hold Key::S, for 500 ms)?;
    sleep!(200 ms);
    key!(hold Key::A, for 500 ms)?;

    // Walk to the `Override Map` menu.
    key!(hold Key::D, for 1250 ms)?;
    sleep!(200 ms);
    key!(hold Key::S, for 2500 ms)?;
    sleep!(200 ms);

    // Override the map.
    key!(hold Key::E, for 500 ms)?;
    sleep!(500 ms);
    mouse!(click Button::Left, at SEARCH_BAR)?;
    sleep!(200 ms);
    key!(type map.search_term())?;
    sleep!(200 ms);
    mouse!(click Button::Left, at MAP_SELECT_BOX)?;
    sleep!(500 ms);

    // Walk to the voting panel.
    key!(hold Key::S, for 1750 ms)?;
    sleep!(200 ms);
    key!(hold Key::A, for 700 ms)?;
    sleep!(200 ms);
    key!(hold Key::D, for 2600 ms)?;
    sleep!(200 ms);

    // Vote and ready up.
    key!(hold Key::E, for 500 ms)?;
    sleep!(200 ms);
    mouse!(click Button::Left, at READY)?;

    Ok(())
}