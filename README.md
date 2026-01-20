# Freecycle

A Rust CLI tool for structured indoor cycling workouts without subscriptions.

## Features

* **Interval-based workouts** - Define resistance and cadence targets
* **Simple ride format** - TOML files you can hand-edit
* **Local-first** - No cloud, no tracking, no subscription
* **System notifications** - Know when It's time to switch up your resistance and cadence
* **System bar display** - Know your resistance and cadence targets at a glance

## Installation

```bash
cargo build --release
sudo cp target/release/freecycle /usr/local/bin/
```

## Quick Start

1. Create a rides directory:

```bash
mkdir ~/.config/freecycle/rides
```

2. Add a ride file (see `example_rides/example_rides/15_second_test_ride.toml` for example)

3. Start riding:

```bash
freecycle start ~/.config/freecycle/rides/15_second_test_ride.toml
```

## License

MIT
