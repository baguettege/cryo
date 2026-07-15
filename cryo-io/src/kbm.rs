use crate::sleep;
use std::{cell::RefCell, time::Duration};
use enigo::{Enigo, Settings, Coordinate, Direction, Axis, Mouse, Keyboard};
use anyhow::Result;

/// A physical mouse button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
}

impl From<Button> for enigo::Button {
    fn from(button: Button) -> Self {
        match button {
            Button::Left => Self::Left,
            Button::Right => Self::Right,
        }
    }
}

/// The direction of scroll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scroll {
    Down,
    Up,
}

/// A physical keyboard key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Zero,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    Esc,
    Tab,
    CapsLock,
    Shift,
    Ctrl,
    Super,
    Alt,
    Space,
    Backspace,
    Enter,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
}

impl From<Key> for enigo::Key {
    fn from(key: Key) -> Self {
        match key {
            Key::A => Self::A,
            Key::B => Self::B,
            Key::C => Self::C,
            Key::D => Self::D,
            Key::E => Self::E,
            Key::F => Self::F,
            Key::G => Self::G,
            Key::H => Self::H,
            Key::I => Self::I,
            Key::J => Self::J,
            Key::K => Self::K,
            Key::L => Self::L,
            Key::M => Self::M,
            Key::N => Self::N,
            Key::O => Self::O,
            Key::P => Self::P,
            Key::Q => Self::Q,
            Key::R => Self::R,
            Key::S => Self::S,
            Key::T => Self::T,
            Key::U => Self::U,
            Key::V => Self::V,
            Key::W => Self::W,
            Key::X => Self::X,
            Key::Y => Self::Y,
            Key::Z => Self::Z,
            Key::One => Self::Unicode('1'),
            Key::Two => Self::Unicode('2'),
            Key::Three => Self::Unicode('3'),
            Key::Four => Self::Unicode('4'),
            Key::Five => Self::Unicode('5'),
            Key::Six => Self::Unicode('6'),
            Key::Seven => Self::Unicode('7'),
            Key::Eight => Self::Unicode('8'),
            Key::Nine => Self::Unicode('9'),
            Key::Zero => Self::Unicode('0'),
            Key::F1 => Self::F1,
            Key::F2 => Self::F2,
            Key::F3 => Self::F3,
            Key::F4 => Self::F4,
            Key::F5 => Self::F5,
            Key::F6 => Self::F6,
            Key::F7 => Self::F7,
            Key::F8 => Self::F8,
            Key::F9 => Self::F9,
            Key::F10 => Self::F10,
            Key::F11 => Self::F11,
            Key::F12 => Self::F12,
            Key::Esc => Self::Escape,
            Key::Tab => Self::Tab,
            Key::CapsLock => Self::CapsLock,
            Key::Shift => Self::Shift,
            Key::Ctrl => Self::Control,
            Key::Super => Self::Meta,
            Key::Alt => Self::Alt,
            Key::Space => Self::Space,
            Key::Backspace => Self::Backspace,
            Key::Enter => Self::Return,
            Key::ArrowUp => Self::UpArrow,
            Key::ArrowDown => Self::DownArrow,
            Key::ArrowLeft => Self::LeftArrow,
            Key::ArrowRight => Self::RightArrow,
        }
    }
}

thread_local! {
    static KBM: RefCell<Kbm> =
        RefCell::new(Kbm::new().expect("failed to initialize input device"));
}

/// Keyboard and mouse input device.
pub struct Kbm {
    enigo: Enigo,
}

impl Kbm {
    /// Constructs a new [`Kbm`], returning [`Err`] if the new connection could
    /// not be established.
    pub fn new() -> Result<Self> {
        let enigo = Enigo::new(&Settings::default())?;
        Ok(Self { enigo })
    }

    /// Runs `f` with the thread local instance of [`Kbm`].
    pub fn with<F, R>(f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        KBM.with_borrow_mut(f)
    }
}

impl Kbm {
    /// Moves the cursor to the absolute coordinates `(x, y)`.
    pub fn move_to(&mut self, (x, y): (i32, i32)) -> Result<()> {
        self.enigo.move_mouse(x, y, Coordinate::Abs)?;
        Ok(())
    }

    /// Moves the cursor by the relative coordinates `(dx, dy)`.
    pub fn move_by(&mut self, (dx, dy): (i32, i32)) -> Result<()> {
        self.enigo.move_mouse(dx, dy, Coordinate::Rel)?;
        Ok(())
    }

    /// Clicks `button`.
    pub fn click(&mut self, button: Button) -> Result<()> {
        self.enigo.button(button.into(), Direction::Click)?;
        Ok(())
    }

    /// Clicks and holds `button`.
    pub fn mouse_down(&mut self, button: Button) -> Result<()> {
        self.enigo.button(button.into(), Direction::Press)?;
        Ok(())
    }

    /// Releases `button`.
    pub fn mouse_up(&mut self, button: Button) -> Result<()> {
        self.enigo.button(button.into(), Direction::Release)?;
        Ok(())
    }

    /// Scrolls by `amount` in the given direction. Note that `amount` has no set
    /// unit; it is an arbitrary value.
    pub fn scroll(&mut self, direction: Scroll, amount: u32) -> Result<()> {
        let amount = match direction {
            Scroll::Down => -(amount as i32),
            Scroll::Up => amount as i32,
        };

        self.enigo.scroll(amount, Axis::Vertical)?;
        Ok(())
    }
}

impl Kbm {
    /// Presses `key`.
    pub fn press(&mut self, key: Key) -> Result<()> {
        self.enigo.key(key.into(), Direction::Click)?;
        Ok(())
    }

    /// Presses and holds `key`.
    pub fn key_down(&mut self, key: Key) -> Result<()> {
        self.enigo.key(key.into(), Direction::Press)?;
        Ok(())
    }

    /// Releases `key`.
    pub fn key_up(&mut self, key: Key) -> Result<()> {
        self.enigo.key(key.into(), Direction::Release)?;
        Ok(())
    }

    /// Types the given ASCII text. Uppercase characters are typed by holding down
    /// the Shift key followed by its lowercase counterpart. Non-ASCII text may
    /// produce unpredictable results.
    pub fn type_ascii(&mut self, text: &str) -> Result<()> {
        for c in text.chars() {
            // Uppercase characters must be entered by holding Shift as they do not
            // work in `Key::Unicode`, for example `Key::Unicode('A')` will
            // not enter anything.
            if c.is_ascii_uppercase() {
                self.key_down(Key::Shift)?;
                self.enigo.key(enigo::Key::Unicode(c.to_ascii_lowercase()), Direction::Click)?;
                self.key_up(Key::Shift)?;
            } else {
                self.enigo.key(enigo::Key::Unicode(c), Direction::Click)?;
            }

            sleep!(20 ms);
        }

        Ok(())
    }
}

impl Kbm {
    /// Holds `button` down for `duration`.
    pub fn mouse_hold(&mut self, button: Button, duration: Duration) -> Result<()> {
        self.mouse_down(button)?;
        sleep!(duration);
        self.mouse_up(button)?;
        Ok(())
    }

    /// Clicks `button` at the absolute coordinates `(x, y)`.
    ///
    /// Due to the Roblox GUI sometimes failing to recognize the cursor is hovering
    /// after it has moved, this will:
    /// - move the mouse slightly once at `(x, y)`
    /// - sleep for a set duration before clicking to give the GUI element time to
    ///   process the hover
    ///
    /// Note that this isn't guaranteed behavior, rather best-effort, so rolling
    /// your own solution manually may be preferred for certainty.
    pub fn click_at(&mut self, button: Button, (x, y): (i32, i32)) -> Result<()> {
        self.move_to((x, y))?;

        // Move slightly so that the GUI recognizes the cursor is hovering.
        self.move_by((-1, -1))?;
        self.move_by((1, 1))?;

        // Give the GUI time to process the hover before clicking.
        sleep!(20 ms);

        self.click(button)?;
        Ok(())
    }

    /// Holds `key` down for `duration`.
    pub fn key_hold(&mut self, key: Key, duration: Duration) -> Result<()> {
        self.key_down(key)?;
        sleep!(duration);
        self.key_up(key)?;
        Ok(())
    }
}

/// Mouse controls.
///
/// Each command delegates to the corresponding [`Kbm`] method:
/// - `mouse!(move to (960, 540))` - [`Kbm::move_to`]
/// - `mouse!(move by (10, 10))` - [`Kbm::move_by`]
/// - `mouse!(click Button::Left)` - [`Kbm::click`]
/// - `mouse!(click Button::Left, at (960, 540))` - [`Kbm::click_at`]
/// - `mouse!(down Button::Right)` - [`Kbm::mouse_down`]
/// - `mouse!(up Button::Right)` - [`Kbm::mouse_up`]
/// - `mouse!(scroll Scroll::Down, by 10)` - [`Kbm::scroll`]
#[macro_export]
macro_rules! mouse {
    (move to $point:expr) => {
        $crate::Kbm::with(|kbm| kbm.move_to($point))
    };
    (move by $point:expr) => {
        $crate::Kbm::with(|kbm| kbm.move_by($point))
    };
    (click $button:expr) => {
        $crate::Kbm::with(|kbm| kbm.click($button))
    };
    (click $button:expr, at $point:expr) => {
        $crate::Kbm::with(|kbm| kbm.click_at($button, $point))
    };
    (down $button:expr) => {
        $crate::Kbm::with(|kbm| kbm.mouse_down($button))
    };
    (up $button:expr) => {
        $crate::Kbm::with(|kbm| kbm.mouse_up($button))
    };
    (scroll $scroll:expr, by $amount:expr) => {
        $crate::Kbm::with(|kbm| kbm.scroll($scroll, $amount))
    };
}

/// Keyboard controls.
///
/// Each command delegates to the corresponding [`Kbm`] method:
/// - `key!(press Key::A)` - [`Kbm::press`]
/// - `key!(down Key::W)` - [`Kbm::key_down`]
/// - `key!(up Key::W)` - [`Kbm::key_up`]
/// - `key!(type "Abyssal Trench")` - [`Kbm::type_ascii`]
/// - `key!(hold Key::S, for 500 ms)` - [`Kbm::key_hold`] and [`duration`](crate::duration)
/// - `key!(hold Key::S, for Duration::from_secs(4))` - [`Kbm::key_hold`]
#[macro_export]
macro_rules! key {
    (press $key:expr) => {
        $crate::Kbm::with(|kbm| kbm.press($key))
    };
    (down $key:expr) => {
        $crate::Kbm::with(|kbm| kbm.key_down($key))
    };
    (up $key:expr) => {
        $crate::Kbm::with(|kbm| kbm.key_up($key))
    };
    (type $text:expr) => {
        $crate::Kbm::with(|kbm| kbm.type_ascii($text))
    };
    (hold $key:expr, for $duration:literal $unit:ident) => {
        $crate::Kbm::with(|kbm| kbm.key_hold($key, $crate::duration!($duration $unit)))
    };
    (hold $key:expr, for $duration:expr) => {
        $crate::Kbm::with(|kbm| kbm.key_hold($key, $duration))
    };
}