use anyhow::Context;
use freeride::{
    Interval,
    ride::{Ride, parse, validate},
};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

static LOOP_DURATION: u64 = 500;

fn main() {
    let ride_path_str = "/Users/javon/Developer/freeride/example_rides/15_second_test_ride.toml";
    let ride_path = PathBuf::from(ride_path_str);

    let ride: Ride = parse(ride_path)
        .context("Could not parse ride file")
        // LOL, fix this later
        .unwrap();

    let validated_ride = validate(&ride)
        .context("Ride file is invalid")
        // TODO: fix unwrap
        .unwrap();

    println!("Starting ride loop");

    start_ride(&validated_ride);

    println!("\n Ride complete!");
}

fn start_ride(ride: &Ride) {
    let intervals: &Vec<Interval> = &ride.intervals;
    let ride_start = Instant::now();
    let mut last_interval_idx = 0;

    loop {
        let elapsed = ride_start.elapsed();
        let elapsed_secs = elapsed.as_secs() as i32;

        let mut current_interval_idx = 0;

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

        // Is the ride done?
        let total_duration: i32 = intervals.iter().map(|i| i.duration).sum();
        if elapsed_secs >= total_duration {
            break;
        }

        std::thread::sleep(Duration::from_millis(LOOP_DURATION))
    }
}
