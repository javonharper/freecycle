use crate::{Interval, Ride, SessionCommand};
use anyhow::Result;
use std::{sync::Arc, time::Duration};
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub struct NotificationEvent {
    pub title: String,
    pub subtitle: String,
    pub message: String,
}

pub struct SessionRunner {
    ride: Arc<Ride>,
    status_sender: mpsc::UnboundedSender<StatusUpdate>,
    notification_sender: mpsc::UnboundedSender<NotificationEvent>,
    command_receiver: mpsc::Receiver<SessionCommand>,
}

impl SessionRunner {
    pub fn new(
        ride: Ride,
        status_sender: mpsc::UnboundedSender<StatusUpdate>,
        notification_sender: mpsc::UnboundedSender<NotificationEvent>,
    ) -> (Self, mpsc::Sender<SessionCommand>) {
        let (tx, command_receiver) = mpsc::channel(10);

        let runner = SessionRunner {
            ride: Arc::new(ride),
            command_receiver,
            status_sender,
            notification_sender,
        };

        (runner, tx)
    }

    pub async fn start(mut self) -> Result<()> {
        let ride = &self.ride;

        // println!("[Runner] Sending session start notification");
        // let _ = self.notification_sender.send(NotificationEvent {
        //     title: "Freeride".to_string(),
        //     subtitle: "Session Started".to_string(),
        //     message: format!("Starting \"{}\"", ride.name),
        // });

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

                // println!("[Runner] Sending new interval notification");
                let duration_mins = interval.duration / 60;
                let duration_secs = interval.duration % 60;
                let _ = self.notification_sender.send(NotificationEvent {
                    title: "Freeride".to_string(),
                    subtitle: format!("{} - {}", interval.description,
                        if duration_secs == 0 {
                            format!("{} min", duration_mins)
                        } else {
                            format!("{}:{:02} min", duration_mins, duration_secs)
                        }
                    ),
                    message: format!("Resistance: {}, Cadence: {}", interval.resistance, interval.cadence),
                });

                last_interval_idx = Some(current_interval_idx);
            }

            let interval = &intervals[current_interval_idx];
            let interval_elapsed = elapsed_secs - interval.start;
            let interval_remaining = interval.duration - interval_elapsed;
            let total_remaining = total_duration - elapsed_secs;
            let _ = self.status_sender.send(StatusUpdate::Interval {
                elapsed: elapsed_secs,
                resistance: interval.resistance,
                cadence_min: interval.cadence.min,
                cadence_max: interval.cadence.max,
                interval_remaining,
                total_remaining,
            });
                }
            }
        }

        println!("[Runner] Sending session complete notification");
        let _ = self.notification_sender.send(NotificationEvent {
            title: "Freeride".to_string(),
            subtitle: "Session Complete".to_string(),
            message: format!("\"{}\" finished!", ride.name),
        });
        println!("[Runner] Sending Complete status update");
        let _ = self.status_sender.send(StatusUpdate::Complete);
        println!("[Runner] Session runner finished");

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub enum StatusUpdate {
    Interval {
        elapsed: i32,
        resistance: i32,
        cadence_min: i32,
        cadence_max: i32,
        interval_remaining: i32,
        total_remaining: i32,
    },
    Complete,
}
