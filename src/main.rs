use std::fmt;
use std::time::{Duration, Instant};

static LOOP_DURATION: u64 = 500;

fn main() {
    println!("Starting ride loop");

    let intervals = vec![
        Interval {
            description: "Warmup",
            start: 0,
            duration: 5,
            resistance: 30,
            cadence: CadenceRange { min: 80, max: 100 },
        },
        Interval {
            description: "Work",
            start: 5,
            duration: 5,
            resistance: 50,
            cadence: CadenceRange { min: 50, max: (60) },
        },
        Interval {
            description: "Cool down",
            start: 10,
            duration: 5,
            resistance: 20,
            cadence: CadenceRange { min: 60, max: 80 },
        },
    ];

    start_ride(&intervals);

    println!("\n Ride complete!");
}

struct CadenceRange {
    min: i32,
    max: i32,
}

impl fmt::Display for CadenceRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {}", self.min, self.max)
    }
}

struct Interval {
    /// Seconds from ride start
    start: i32,

    // Seconds
    duration: i32,

    resistance: i32,

    cadence: CadenceRange,

    // RESEARCH: Why this type here?
    description: &'static str,
}

fn start_ride(intervals: &Vec<Interval>) {
    let ride_start = Instant::now();
    let mut last_interval_idx = 0;

    loop {
        let elapsed = ride_start.elapsed();
        let elapsed_secs = elapsed.as_secs() as i32;

        let mut current_interval_idx = 0;

        // RESEARCH: Why .enumerate?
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
