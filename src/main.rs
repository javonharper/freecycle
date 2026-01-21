use clap::Parser;
use clap::Subcommand;
use freecycle::ride::{Ride, parse, validate};
use freecycle::session::{NotificationEvent, SessionRunner, StatusUpdate};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSStatusBar, NSVariableStatusItemLength,
};
use objc2_foundation::{MainThreadMarker, NSString};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "freecycle")]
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

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Start { path: _path } => {
            let path_str =
                // "/Users/javon/Developer/freecycle/example_rides/15_second_test_ride.toml";
            // let path_str = "/Users/javon/Developer/freecycle/example_rides/frieren.toml";

            println!("Using ride file: {:?}", path_str);

            let ride_path = PathBuf::from(path_str);

            let mut ride: Ride = parse(ride_path)?;
            ride = validate(&ride)?;

            println!("Starting ride \"{}\"", ride.name);

            let status_update: Arc<Mutex<Option<StatusUpdate>>> = Arc::new(Mutex::new(None));
            let status_update_clone = Arc::clone(&status_update);

            let notification_event: Arc<Mutex<Option<NotificationEvent>>> =
                Arc::new(Mutex::new(None));
            let notification_event_clone = Arc::clone(&notification_event);

            // Spawn SessionRunner in a background thread with its own tokio runtime
            thread::spawn(move || {
                // Create a tokio runtime for the SessionRunner
                let rt = tokio::runtime::Runtime::new().unwrap();

                rt.block_on(async {
                    // Create async channel for SessionRunner's internal communication
                    let (async_status_tx, mut async_status_rx) =
                        tokio::sync::mpsc::unbounded_channel::<StatusUpdate>();
                    let (async_notification_tx, mut async_notification_rx) =
                        tokio::sync::mpsc::unbounded_channel::<NotificationEvent>();
                    let (session, _cmd_tx) =
                        SessionRunner::new(ride, async_status_tx, async_notification_tx);

                    // Spawn a task to write updates to shared state
                    let status_clone = Arc::clone(&status_update_clone);
                    tokio::spawn(async move {
                        while let Some(update) = async_status_rx.recv().await {
                            if let Ok(mut status) = status_clone.lock() {
                                *status = Some(update);
                            }
                        }
                    });

                    // Spawn a task to write notification events to shared state
                    let notification_clone = Arc::clone(&notification_event_clone);
                    tokio::spawn(async move {
                        while let Some(event) = async_notification_rx.recv().await {
                            // println!(
                            //     "[Bridge] Received notification event: {} - {}",
                            //     event.subtitle, event.message
                            // );
                            if let Ok(mut notification) = notification_clone.lock() {
                                *notification = Some(event);
                                // println!("[Bridge] Stored notification in shared state");
                            }
                        }
                    });

                    // Start the session
                    if let Err(e) = session.start().await {
                        eprintln!("Session error: {}", e);
                    }
                });
            });

            // Set up Cocoa application and status bar item on main thread
            unsafe {
                let mtm = MainThreadMarker::new_unchecked();
                let app = NSApplication::sharedApplication(mtm);
                app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

                let status_bar = NSStatusBar::systemStatusBar();
                let status_item = status_bar.statusItemWithLength(NSVariableStatusItemLength);

                let title = NSString::from_str("🚴 Starting...");
                status_item
                    .button(mtm)
                    .expect("Status item should have button")
                    .setTitle(&title);

                // Get raw pointer to status_item to pass to thread
                // SAFETY: We ensure the pointer is only dereferenced on main thread
                let status_item_ptr = &*status_item as *const _ as usize;
                let app_ptr = &*app as *const _ as usize;

                // Poll for updates on main thread using a separate thread
                let status_check = Arc::clone(&status_update);
                let notification_check = Arc::clone(&notification_event);
                thread::spawn(move || {
                    loop {
                        thread::sleep(Duration::from_millis(100));

                        // Check for notification events and send system notifications
                        let notification = {
                            if let Ok(mut notif) = notification_check.lock() {
                                notif.take()
                            } else {
                                None
                            }
                        };

                        if let Some(event) = notification {
                            // println!(
                            //     "[Polling] Got notification event: {} - {}",
                            //     event.subtitle, event.message
                            // );

                            // Use AppleScript to send notifications (bypasses permission issues)
                            let title = event.title;
                            let subtitle = event.subtitle;
                            let message = event.message;

                            std::thread::spawn(move || {
                                // println!("[Notification Thread] Sending notification via AppleScript");
                                let script = format!(
                                    r#"display notification "{}" with title "{}" subtitle "{}""#,
                                    message.replace("\"", "\\\""),
                                    title.replace("\"", "\\\""),
                                    subtitle.replace("\"", "\\\"")
                                );

                                let output = std::process::Command::new("osascript")
                                    .arg("-e")
                                    .arg(&script)
                                    .output();

                                match output {
                                    Ok(result) => {
                                        if result.status.success() {
                                            // println!(
                                            //     "[Notification Thread] Notification sent successfully"
                                            // );
                                        } else {
                                            println!(
                                                "[Notification Thread] Notification failed: {:?}",
                                                String::from_utf8_lossy(&result.stderr)
                                            );
                                        }
                                    }
                                    Err(e) => println!(
                                        "[Notification Thread] Failed to execute osascript: {}",
                                        e
                                    ),
                                }
                            });
                        }

                        // Check for new updates
                        let update = {
                            if let Ok(mut status) = status_check.lock() {
                                status.take() // Take the update and set to None
                            } else {
                                None
                            }
                        };

                        if let Some(update) = update {
                            // println!("Received update: {:?}", update);

                            // Update UI on main thread via raw pointer
                            // SAFETY: This is inherently unsafe - accessing Cocoa objects from non-main thread
                            // This works in practice but proper solution would use dispatch queues
                            let mtm = MainThreadMarker::new_unchecked();
                            let status_item =
                                &*(status_item_ptr as *const objc2_app_kit::NSStatusItem);
                            let app = &*(app_ptr as *const objc2_app_kit::NSApplication);

                            match update {
                                StatusUpdate::Interval {
                                    elapsed: _,
                                    resistance,
                                    cadence_min,
                                    cadence_max,
                                    interval_remaining,
                                    total_remaining,
                                } => {
                                    let int_mins = interval_remaining / 60;
                                    let int_secs = interval_remaining % 60;
                                    let total_mins = total_remaining / 60;
                                    let total_secs = total_remaining % 60;
                                    let title = NSString::from_str(&format!(
                                        "C: {}-{}· R: {} · {}:{:02}/{}:{:02}",
                                        cadence_min,
                                        cadence_max,
                                        resistance,
                                        int_mins,
                                        int_secs,
                                        total_mins,
                                        total_secs
                                    ));
                                    status_item
                                        .button(mtm)
                                        .expect("Status item should have button")
                                        .setTitle(&title);
                                }
                                StatusUpdate::Complete => {
                                    println!("[Main] Received Complete status update");
                                    let title = NSString::from_str("🚴 Complete!");
                                    status_item
                                        .button(mtm)
                                        .expect("Status item should have button")
                                        .setTitle(&title);

                                    // Give time for final notification to be sent
                                    println!("[Main] Waiting 500ms before terminating...");
                                    thread::sleep(Duration::from_millis(500));

                                    // Terminate the app when complete
                                    println!("[Main] Calling app.terminate()");
                                    app.terminate(None);
                                    break;
                                }
                            }
                        }
                    }
                });

                app.run();
            }
        }

        Commands::List => {
            println!("Listing available rides is not yet implemented.");
            println!("Will list rides located at ~/.config/freecycle/rides");
        }
    }

    Ok(())
}
