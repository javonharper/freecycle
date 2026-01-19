use anyhow::Result;

use crate::ride::Ride;

pub fn validate(ride: &Ride) -> Result<Ride> {
    // Placeholder for validation logic
    // TODO
    // Check that intervals are sorted by start times
    // Check there are no gaps or overlaps between intervals
    // Check that resistance and cadence values are within acceptable ranges
    Ok(ride.clone())
}
