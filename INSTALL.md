# Installation Guide for Ricks Control System

## Prerequisites

### On Development Machine
- Rust toolchain (1.70+)
- Cargo package manager

### On Raspberry Pi
- Raspberry Pi OS (64-bit recommended for Pi 5)
- OpenGL ES 2.0+ support
- X11 or Wayland display server

## Building

### Standard Build (Development)
```bash
cargo build
```

### Release Build
```bash
cargo build --release
```

### Cross-Compilation for Raspberry Pi

#### For ARM64 (Raspberry Pi 3/4/5 - 64-bit OS)
```bash
# Install cross-compiler
rustup target add aarch64-unknown-linux-gnu

# Build
cargo build --release --target=aarch64-unknown-linux-gnu
```

#### For ARMv7 (Raspberry Pi 2/3/4 - 32-bit OS)
```bash
# Install cross-compiler
rustup target add armv7-unknown-linux-gnueabihf

# Build
cargo build --release --target=armv7-unknown-linux-gnueabihf
```

## Running

### On Development Machine
```bash
cargo run
```

or with logging:
```bash
RUST_LOG=info cargo run
```

### On Raspberry Pi

1. Copy the binary to your Pi:
```bash
scp target/aarch64-unknown-linux-gnu/release/ricks-control-system pi@raspberrypi.local:~/
```

2. SSH into your Pi and run:
```bash
ssh pi@raspberrypi.local
./ricks-control-system
```

## Raspberry Pi Setup

1. Install required packages:
```bash
sudo apt update
sudo apt install -y libssl-dev pkg-config libfontconfig1-dev
```

2. Enable hardware acceleration (optional but recommended):
```bash
# Edit /boot/config.txt
sudo nano /boot/config.txt

# Add or ensure these lines:
dtoverlay=vc4-fkms-v3d
gpu_mem=256
```

3. Reboot:
```bash
sudo reboot
```

## Configuration

Edit `config/default.toml` to customize settings:
- Window size and fullscreen mode
- Theme colors (magenta, cyan, etc.)
- Layout percentages
- Raspberry Pi specific settings

## Troubleshooting

### Graphics Issues on Pi
- Ensure hardware acceleration is enabled
- Try running with: `LIBGL_ALWAYS_SOFTWARE=1 ./ricks-control-system`

### Performance Issues
- Use release builds on Pi: `--release` flag
- Adjust `target_fps` in config
- Reduce window resolution

## Development

Run with hot-reload:
```bash
cargo watch -x run
```

Format code:
```bash
cargo fmt
```

Run linter:
```bash
cargo clippy
```
