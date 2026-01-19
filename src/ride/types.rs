use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Ride {
    pub name: String,
    pub duration: i32,
    pub description: String,
    pub intervals: Vec<Interval>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Interval {
    /// Seconds from ride start
    pub start: i32,

    // Total duration of the interval in seconds
    pub duration: i32,

    pub resistance: i32,

    pub cadence: CadenceRange,

    pub description: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CadenceRange {
    pub min: i32,
    pub max: i32,
}

impl fmt::Display for CadenceRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {}", self.min, self.max)
    }
}
