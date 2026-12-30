use std::{fmt, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    pub const ALL: [Waypoint; 6] = [
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ];

    pub const fn as_char(self) -> char {
        match self {
            Waypoint::Red => 'r',
            Waypoint::Orange => 'o',
            Waypoint::Yellow => 'y',
            Waypoint::Green => 'g',
            Waypoint::Blue => 'b',
            Waypoint::Violet => 'v',
        }
    }

    pub const fn from_char(c: char) -> Option<Self> {
        Some(match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidWaypoint(pub char);

impl fmt::Display for InvalidWaypoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid Waypoint character {:?}", self.0)
    }
}
impl std::error::Error for InvalidWaypoint {}

impl TryFrom<char> for Waypoint {
    type Error = InvalidWaypoint;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        Waypoint::from_char(c).ok_or(InvalidWaypoint(c))
    }
}

impl From<Waypoint> for char {
    fn from(c: Waypoint) -> char {
        c.as_char()
    }
}

impl fmt::Display for Waypoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_char())
    }
}

impl FromStr for Waypoint {
    type Err = InvalidWaypoint;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut it = s.chars();
        match (it.next(), it.next()) {
            (Some(c), None) => c.try_into(),
            (Some(c), Some(_)) => Err(InvalidWaypoint(c)),
            (None, _) => Err(InvalidWaypoint('\0')),
        }
    }
}
