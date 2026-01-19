use anyhow::{Context, Ok};
use clap::Parser;
use clap::Subcommand;
use freeride::ride::{Ride, parse, validate};
use freeride::session::SessionRunner;
use std::path::PathBuf;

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

            let ride: Ride = parse(ride_path)
                .context("Could not parse ride file")
                // Fix this later
                .unwrap();

            let validated_ride = validate(&ride)
                .context("Ride file is invalid")
                // Fix unwrap
                .unwrap();

            println!("Starting ride \"{}\"", validated_ride.name);
            let session = SessionRunner::new(validated_ride);
            let start = session.start();
            // Calling await on `start` actually runs the session loop
            start.await?;

            println!("\nRide complete!");
        }

        Commands::List => {
            println!("Listing available rides is not yet implemented.");
            println!("Will list rides fro ~/.config/freeride/rides");
        }
    }

    Ok(())
}
