//! Input event recorder for capturing screen coordinates and key presses
//! to develop macros for TDS.
//!
//! # Controls
//!
//! - `F8` to exit
//! - `F7` to toggle event recording
//!
//! # Events
//!
//! - `lmb` records the cursor's screen coordinates
//! - `E`, `X`, `1`, `2`, `3`, `4`, and `5` records key presses

use std::{fmt::{Display, Formatter}, process, time::Instant};
use rdev::EventType;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Event {
    Mouse { button: Button, point: Point },
    Key(Key),
}

impl Display for Event {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Event::Mouse { button, point } => write!(f, "{button} {point}"),
            Event::Key(key) => write!(f, "{key}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Left,
    Right,
}

impl TryFrom<rdev::Button> for Button {
    type Error = ();

    fn try_from(button: rdev::Button) -> Result<Self, Self::Error> {
        match button {
            rdev::Button::Left => Ok(Self::Left),
            rdev::Button::Right => Ok(Self::Right),
            _ => Err(()),
        }
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Button::Left => "lmb",
            Button::Right => "rmb",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Display for Point {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Key {
    E,
    X,
    One,
    Two,
    Three,
    Four,
    Five,
}

impl TryFrom<rdev::Key> for Key {
    type Error = ();

    fn try_from(key: rdev::Key) -> Result<Self, Self::Error> {
        match key {
            rdev::Key::Num1 => Ok(Self::One),
            rdev::Key::Num2 => Ok(Self::Two),
            rdev::Key::Num3 => Ok(Self::Three),
            rdev::Key::Num4 => Ok(Self::Four),
            rdev::Key::Num5 => Ok(Self::Five),
            rdev::Key::KeyE => Ok(Self::E),
            rdev::Key::KeyX => Ok(Self::X),
            _ => Err(()),
        }
    }
}

impl Display for Key {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Key::E => "e",
            Key::X => "x",
            Key::One => "1",
            Key::Two => "2",
            Key::Three => "3",
            Key::Four => "4",
            Key::Five => "5",
        })
    }
}

struct Recorder {
    start: Instant,
    last: Instant,
    point: Point,
    ignore: bool,
}

impl Recorder {
    fn handle(&mut self, event: EventType) {
        match event {
            EventType::KeyPress(key) => {
                match key {
                    rdev::Key::F8 => process::exit(0),
                    rdev::Key::F7 => {
                        self.ignore = !self.ignore;
                        return;
                    },
                    _ => {}
                }

                if let Ok(key) = Key::try_from(key) {
                   self.record(Event::Key(key));
                }
            }
            EventType::ButtonPress(button) => {
                if let rdev::Button::Right = button {

                }

                if let Ok(button) = Button::try_from(button) {
                    self.record(Event::Mouse { button, point: self.point });
                }
            }
            EventType::MouseMove { x, y } => {
                self.point = Point { x, y };
            }
            _ => {}
        }
    }

    fn record(&mut self, event: Event) {
        if self.ignore { return; }

        let now = Instant::now();
        let elapsed = now - self.start;
        let since_last = now - self.last;
        self.last = now;

        println!(
            "{:.2}s | {:.2}s | {event}",
            elapsed.as_secs_f64(), since_last.as_secs_f64(),
        );
    }
}

fn main() {
    println!("F8 to exit");
    println!("elapsed | since last | event");

    let start = Instant::now();
    let last = start;
    let point = Point { x: 0.0, y: 0.0 };
    let ignore = false;

    let mut recorder = Recorder { start, last, point, ignore };
    let result = rdev::listen(move |event| {
        recorder.handle(event.event_type);
    });

    if let Err(e) = result {
        eprintln!("error when listening for events: {e:?}");
        process::exit(1);
    }
}