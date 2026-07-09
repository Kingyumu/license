# Jetbrains Licenses

A GUI tool for generating and managing JetBrains product licenses, built with Rust and egui.

## Features

- **License Generation**: Generate activation licenses for JetBrains products
- **Auto Config**: Automatically inject `ja-netfilter` into vmoptions files
- **Manual Config**: Download `jetbra.zip` and manually configure vmoptions
- **Clipboard Support**: One-click copy of generated licenses and configuration
- **Product Code Management**: Support custom product codes in advanced mode
- **Multi-product Support**: Built-in support for all JetBrains products

## Screenshots

```
+------------------------------------------------------------------+
| Licensed to [______] / [______]  Valid Years [50]  [Get] [Copy]   |
+------------------------------------------------------------------+
|                                                                    |
| Jetbrains Licenses                                                 |
| ------------------------------------------------------------------ |
| Generated license output here...                                   |
|                                                                    |
+------------------------------------------------------------------+
| [Auto Config] [Manual Config]                                      |
| ------------------------------------------------------------------ |
| Select vmoptions file and inject it                                |
| [path/to/vmoptions] [📁 .vmoptions] [Inject]                      |
+------------------------------------------------------------------+
```

## Download

Download the latest release from [GitHub Releases](https://github.com/Kingyumu/license/releases).

## Usage

### Auto Config (Recommended)

1. Run the application
2. Click `Get` to generate a license
3. Copy the license and activate in JetBrains product
4. Go to **Auto Config** tab
5. Select the `.vmoptions` file from your JetBrains installation folder
6. Click `Inject` to automatically configure

### Manual Config

1. Run the application
2. Click `Get` to generate a license
3. Go to **Manual Config** tab
4. Click `Download` to get `jetbra.zip`
5. Extract the zip file
6. Add the `-javaagent` line to your vmoptions file
7. Add the `power.conf` result line if needed

## Build from Source

### Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs))

### Build

```bash
# Clone the repository
git clone https://github.com/Kingyumu/license.git
cd license

# Build release version
cargo build --release

# The binary will be at target/release/license.exe
```

## Tech Stack

- **GUI Framework**: [egui](https://github.com/emilk/egui) / [eframe](https://github.com/emilk/egui)
- **Cryptography**: RSA (SHA1withRSA PKCS1v15 signing)
- **Certificate**: X.509 certificate handling
- **Archive**: ZIP file handling
- **Clipboard**: Cross-platform clipboard support

## License

This project is for educational purposes only.

## Author

Built by Leichengjie
