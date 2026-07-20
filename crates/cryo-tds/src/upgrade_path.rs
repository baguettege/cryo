use std::fmt::{Formatter, Display};

/// Identifies which upgrade path to interact with for a tower.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UpgradePath {
    /// The single upgrade path used by towers with only one upgrade path and
    /// early upgrades on towers with two upgrade paths.
    Single,
    /// The top upgrade path of a tower with two upgrade paths,
    Top,
    /// The bottom upgrade path of a tower with two upgrade paths,
    Bottom,
}

impl Display for UpgradePath {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            UpgradePath::Single => "single",
            UpgradePath::Top => "top",
            UpgradePath::Bottom => "bottom",
        })
    }
}