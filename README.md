# Ricks Control System

A scalable GUI control system built with Rust for Raspberry Pi.

## Features

- **Fully Scalable GUI**: All layouts use percentage-based positioning
- **Tab-Based Interface**: 6 tabs - Home, Fans, Lights, Switches, Setup, and Misc
- **Custom Theme**: Black background with magenta and cyan outlined tabs
- **Sprite Support**: Asset management for images and sprites
- **Raspberry Pi Optimized**: Built specifically for Pi 3, 4, and 5
- **Extensible**: Easy to add new tabs, colors, and features

## Project Structure

```
ricks-control-system/
├── src/
│   ├── main.rs              # Application entry point
│   ├── app.rs               # Main application logic
│   ├── theme.rs             # Theme and color definitions
│   ├── tabs/                # Tab implementations
│   │   ├── mod.rs
│   │   ├── home.rs          # Home tab
│   │   ├── fans.rs          # Fans tab
│   │   ├── lights.rs        # Lights tab
│   │   ├── switches.rs      # Switches tab
│   │   ├── setup.rs         # Setup tab
│   │   └── misc.rs          # Misc tab
│   ├── widgets/             # Custom UI widgets
│   │   └── mod.rs
│   └── utils/               # Utility functions
│       └── mod.rs
├── assets/
│   ├── sprites/             # Image assets and sprites
│   └── fonts/               # Custom fonts
├── config/
│   └── default.toml         # Configuration file
├── Cargo.toml               # Rust dependencies
└── build.rs                 # Build configuration
```

## Quick Start

### Build and Run
```bash
cargo run
```

### Build for Raspberry Pi
```bash
cargo build --release --target=aarch64-unknown-linux-gnu
```

See [INSTALL.md](INSTALL.md) for detailed installation instructions.

## Configuration

Edit `config/default.toml` to customize:
- Window settings (default: 1280x1024)
- Theme colors (magenta, cyan, and more)
- Layout percentages
- Raspberry Pi specific optimizations

## Adding New Tabs

1. Create a new file in `src/tabs/` (e.g., `monitoring.rs`)
2. Implement the `Tab` trait
3. Add to `src/tabs/mod.rs`
4. Update `TabType` enum in `src/app.rs`
5. Add tab button and routing in `RicksControlSystem`

## Theme Colors

Default color scheme:
- **Background**: Black (#000000)
- **Primary**: Magenta (#FF00FF)
- **Secondary**: Cyan (#00FFFF)
- **Accent**: Purple (#8000FF)

Colors are fully customizable in the theme configuration.

## License

MIT License - See LICENSE file for details

## Author

Rick