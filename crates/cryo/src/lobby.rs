use crate::{
    Result, Button, Difficulty, sleep, mouse, info,
    gui::{Element, lobby::{PLAY, play, login_rewards}},
};

/// Claims the daily login reward. This assumes the player is currently in
/// the `Login Rewards` menu.
pub fn claim_login_reward() -> Result<()> {
    use login_rewards::{CLAIM, CLOSE};

    mouse!(click Button::Left, at CLAIM)?;
    sleep!(500 ms);
    mouse!(click Button::Left, at CLOSE)?;

    Ok(())
}

/// Enters a solo survival match with the given difficulty. This assumes the
/// player is currently in the main lobby with no menu open.
///
/// This does not wait for the match to load, and returns immediately
/// once the `Solo` squad size button has been clicked.
pub fn enter_match(difficulty: Difficulty) -> Result<()> {
    use play::{SURVIVAL, survival::squad_size::SOLO};

    info!("entering match: {difficulty}");
    
    mouse!(click Button::Left, at PLAY)?;
    sleep!(500 ms);
    mouse!(click Button::Left, at SURVIVAL)?;
    sleep!(500 ms);
    mouse!(click Button::Left, at difficulty.position())?;
    sleep!(500 ms);
    mouse!(click Button::Left, at SOLO)?;

    Ok(())
}