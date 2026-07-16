//! Absolutely coordinates for GUI elements at `1920x1080` in TDS.
//!
//! Modules mirror the game's actual menu structure. For example,
//! [`lobby::play::survival`] contains the GUI reached within the lobby via
//! `PLAY` -> `Survival`, and so on.

/// A GUI element with a fixed position on a `1920x1080` screen.
pub trait Position {
    /// Returns the position of this value at `1920x1080`.
    fn position(&self) -> (i32, i32);
}

pub mod lobby {
    pub const PLAY: (i32, i32) = (955, 910);

    pub mod play {
        pub const SURVIVAL: (i32, i32) = (955, 565);
        
        pub mod survival {
            pub const EASY: (i32, i32) = (350, 550);
            pub const CASUAL: (i32, i32) = (605, 550);
            pub const INTERMEDIATE: (i32, i32) = (845, 550);
            pub const MOLTEN: (i32, i32) = (1085, 550);
            pub const FALLEN: (i32, i32) = (1325, 550);
            pub const FROST: (i32, i32) = (1495, 550);

            pub mod squad_size {
                pub const SOLO: (i32, i32) = (780, 450);
            }
        }
    }

    pub mod login_rewards {
        pub const CLAIM: (i32, i32) = (960, 795);
        pub const CLOSE: (i32, i32) = (960, 795);
    }
}

pub mod map_select {
    pub const READY: (i32, i32) = (965, 905);
    pub const ADD_MODIFIERS: (i32, i32) = (55, 1015);

    pub mod add_modifiers {
        pub const HIDDEN_ENEMIES: (i32, i32) = (800, 375);
        pub const GLASS: (i32, i32) = (900, 375);
        pub const EXPLODING_ENEMIES: (i32, i32) = (1000, 375);
        pub const LIMITATION_MAKES_CREATIVITY: (i32, i32) = (1100, 375);
        pub const COMMITTED: (i32, i32) = (800, 475);
        pub const HEALTHY_ENEMIES: (i32, i32) = (900, 475);
        pub const SPEEDY_ENEMIES: (i32, i32) = (1000, 475);
        pub const QUARANTINE: (i32, i32) = (1100, 475);
        pub const FOG: (i32, i32) = (800, 575);
        pub const FLYING_ENEMIES: (i32, i32) = (900, 575);
        pub const BROKE: (i32, i32) = (1000, 575);
        pub const JAILED_TOWERS: (i32, i32) = (1100, 575);
        /// Requires scrolling to the bottom of the menu.
        pub const INFLATION: (i32, i32) = (800, 575);
        pub const VOTE_FOR_MODIFIERS: (i32, i32) = (1125, 915);
    }

    pub mod override_map {
        pub const SEARCH_BAR: (i32, i32) = (950, 225);
        pub const MAP_SELECT_BOX: (i32, i32) = (740, 335);
    }
}

pub mod match_start {
    pub const READY: (i32, i32) = (1035, 185);
}

pub mod match_end {
    pub const RESTART_MATCH: (i32, i32) = (815, 830);
    pub const PLAY_AGAIN: (i32, i32) = (815, 830);
    pub const RETURN_TO_LOBBY: (i32, i32) = (815, 1090);
}