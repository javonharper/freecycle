use crate::{Interval, Ride, SessionCommand, SessionState, SessionStatus};
use anyhow::Result;
use mac_notification_sys::*;
use std::{sync::Arc, time::Duration};
use tokio::sync::mpsc;

pub struct SessionRunner {
    ride: Arc<Ride>,
    state: SessionState,
    command_receiver: mpsc::Receiver<SessionCommand>,
}

fn notify(title: &str, subtitle: &str, message: &str) {
    let title = title.to_string();
    let subtitle = subtitle.to_string();
    let message = message.to_string();

    tokio::task::spawn_blocking(move || {
        let mut notification = Notification::new();
        notification
            .title(&title)
            .subtitle(&subtitle)
            .message(&message)
            .sound(true);
        let _ = notification.send();
    });
}

impl SessionRunner {
    pub fn new(ride: Ride) -> (Self, mpsc::Sender<SessionCommand>) {
        let (tx, cmd_rx) = mpsc::channel(10);

        let runner = SessionRunner {
            ride: Arc::new(ride),
            state: SessionState {
                status: SessionStatus::NotStarted,
            },
            command_receiver: cmd_rx,
        };

        (runner, tx)
    }

    pub async fn start(mut self) -> Result<()> {
        let ride = &self.ride;

        notify(
            "Freeride",
            "Session Started",
            &format!("Starting \"{}\"", ride.name),
        );

        let intervals: &Vec<Interval> = &ride.intervals;
        let start_instant = tokio::time::Instant::now();
        let mut last_interval_idx: Option<usize> = None;

        loop {
            tokio::select! {
                Some(cmd) = self.command_receiver.recv() => {
                    match cmd {
                        SessionCommand::Stop => {
                            break
                        }

                            _ => {}

                    }
                }

                _ = tokio::time::sleep(Duration::from_secs(1)) => {
                    let elapsed = start_instant.elapsed();
                    let elapsed_secs = elapsed.as_secs() as i32;

                    let mut current_interval_idx = 0;


            // Is the ride done?
            let total_duration: i32 = intervals.iter().map(|i| i.duration).sum();
            if elapsed_secs >= total_duration {
                break;
            }

                        for (i, interval) in intervals.iter().enumerate() {
                if elapsed_secs >= interval.start
                    && elapsed_secs < interval.start + interval.duration
                {
                    current_interval_idx = i;
                    break;
                }
            }


            // Have I entered a new interval?
            if Some(current_interval_idx) != last_interval_idx {
                let interval = &intervals[current_interval_idx];
                println!(
                    "New Interval: {} - Resistance: {}, Cadence: {}",
                    interval.description, interval.resistance, interval.cadence
                );

                let message = format!(
                    "Resistance: {}, Cadence: {}",
                     interval.resistance, interval.cadence
                );

                notify("Freeride", &interval.description, &message);

                last_interval_idx = Some(current_interval_idx);
            }

            // Display current interval status
            let interval = &intervals[current_interval_idx];
            println!(
                "\rElapsed: {}s / Interval: {}s - {}",
                elapsed_secs, interval.duration, interval.description
            );






                }
            }
        }

        notify(
            "Freeride",
            "Session Complete",
            &format!("\"{}\" finished!", ride.name),
        );

        Ok(())
    }
}
