# sysviz

A small terminal system monitor in Rust. Shows live CPU usage, memory, and the top 10 processes by CPU in a `ratatui` interface.

## What's in it

- CPU usage (global %) and core count
- Memory used / total in MB
- Top 10 processes sorted by CPU usage: PID, name, CPU%, and memory

Stats refresh every second. Input is polled every 100ms, so quitting doesn't lag behind the refresh tick. On startup the app sleeps for 1 second before starting the loop so the first CPU reading has a sampling window.

## Running it

Requires Rust with Cargo (edition 2021). There are no Linux-only APIs in the code (`sysinfo`, `ratatui`, and `crossterm` all support Windows too), even though the header bar still says Linux.

### Linux / macOS

```sh
git clone https://github.com/ashwinkck/sysviz.git
cd sysviz
cargo run
```

Or build a release binary:

```sh
cargo build --release
./target/release/sysviz
```

### Windows

Install Rust via [rustup](https://rustup.rs/) (when prompted, install the MSVC C++ build tools too). Then in PowerShell:

```powershell
git clone https://github.com/ashwinkck/sysviz.git
cd sysviz
cargo build --release
.\target\release\sysviz.exe
```

If you want to run `sysviz` from anywhere without keeping the repo folder around, you can install it directly with Cargo (it puts `sysviz.exe` in `%USERPROFILE%\.cargo\bin`):

```powershell
cargo install --git https://github.com/ashwinkck/sysviz.git
sysviz
```

(Same `cargo install --git https://github.com/ashwinkck/sysviz.git` command works on Linux and macOS too.)

## Controls

Press `q` (lowercase) or `Esc` to quit and restore the terminal.

## Crates used

- `sysinfo` 0.33 for CPU, memory, and process stats
- `ratatui` 0.29 for layout, borders, and the process table
- `crossterm` 0.28 for raw mode, alternate screen, and key events

## Files

Everything lives in `src/main.rs` right now: terminal setup/teardown, the `App` struct that wraps `sysinfo::System`, the 1-second refresh loop, and the drawing code.
