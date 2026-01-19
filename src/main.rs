use anyhow::{Context, Ok};
use clap::Parser;
use clap::Subcommand;
use freeride::{
    Interval,
    ride::{Ride, parse, validate},
};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

static LOOP_DURATION: u64 = 500;

#[derive(Parser)]
#[command(name = "freeride")]
#[command(about = "Your bike, your rules", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Start { path: PathBuf },
    List,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Start { path: _path } => {
            let path_str = "/Users/javon/Developer/freeride/example_rides/15_second_test_ride.toml";

            println!("Starting ride from file: {:?}", path_str);

            let ride_path = PathBuf::from(path_str);

            let ride: Ride = parse(ride_path)
                .context("Could not parse ride file")
                // Fix this later
                .unwrap();

            let validated_ride = validate(&ride)
                .context("Ride file is invalid")
                // Fix unwrap
                .unwrap();

            println!("Starting ride loop");

            start_ride(&validated_ride);

            println!("\nRide complete!");
        }
        Commands::List => {
            println!("Listing available rides is not yet implemented.");
            println!("Will list rides fro ~/.config/freeride/rides");
        }
    }

    Ok(())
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
