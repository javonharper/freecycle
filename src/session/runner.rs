use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::Result;
static LOOP_DURATION: u64 = 500;
use crate::{Interval, Ride};

pub struct SessionRunner {
    ride: Arc<Ride>,
}

impl SessionRunner {
    pub fn new(ride: Ride) -> Self {
        SessionRunner {
            ride: Arc::new(ride),
        }
    }

    pub async fn start(&self) -> Result<()> {
        println!("Session started for ride: {}", self.ride.name);

        start_ride(&self.ride);

        Ok(())
    }
}

fn start_ride(ride: &Ride) {
    let intervals: &Vec<Interval> = &ride.intervals;
    let ride_start = Instant::now();
    let mut last_interval_idx = 0;

    loop {
        let elapsed = ride_start.elapsed();
        let elapsed_secs = elapsed.as_secs() as i32;

        let mut current_interval_idx = 0;

        // Is the ride done?
        let total_duration: i32 = intervals.iter().map(|i| i.duration).sum();
        if elapsed_secs >= total_duration {
            break;
        }

        for (i, interval) in intervals.iter().enumerate() {
            if elapsed_secs >= interval.start && elapsed_secs < interval.start + interval.duration {
                current_interval_idx = i;
                break;
            }
        }

        // Have I entered a new interval?
        if current_interval_idx != last_interval_idx {
            let interval = &intervals[current_interval_idx];
            println!(
                "New Interval: {} - Resistance: {}, Cadence: {}",
                interval.description, interval.resistance, interval.cadence
            );
            last_interval_idx = current_interval_idx;
        }

        // Display current interval status
        let interval = &intervals[current_interval_idx];
        println!(
            "\rElapsed: {}s / Interval: {}s - {}",
            elapsed_secs, interval.duration, interval.description
        );

        std::thread::sleep(Duration::from_millis(LOOP_DURATION))
    }
}
