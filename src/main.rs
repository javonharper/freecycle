use anyhow::Ok;
use clap::Parser;
use clap::Subcommand;
use freeride::SessionCommand;
use freeride::ride::{Ride, parse, validate};
use freeride::session::SessionRunner;
use std::path::PathBuf;
use tokio::signal;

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

            println!("Using ride file: {:?}", path_str);

            let ride_path = PathBuf::from(path_str);

            let mut ride: Ride = parse(ride_path)?;

            ride = validate(&ride)?;

            println!("Starting ride \"{}\"", ride.name);
            let (session, cmd_tx) = SessionRunner::new(ride);

            tokio::spawn(async move {
                let mut last_signal_time = std::time::Instant::now();

                loop {
                    signal::ctrl_c().await.expect("failed to listen for ctrl+c");

                    let now = std::time::Instant::now();
                    if now.duration_since(last_signal_time).as_secs() < 2 {
                        println!("Stopping ride...");
                        let _ = cmd_tx.send(SessionCommand::Stop).await;
                        break;
                    }

                    last_signal_time = now;
                }
            });

            // Calling await on `start` actually runs the session loop
            session.start().await?;

            println!("\nRide complete!");
        }

        Commands::List => {
            println!("Listing available rides is not yet implemented.");
            println!("Will list rides located at ~/.config/freeride/rides");
        }
    }

    Ok(())
}
