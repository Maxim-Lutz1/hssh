# hssh

A lightweight, interactive SSH host manager for Linux. Organize your servers and connect with a clean terminal interface.

## Install

Requires Rust/Cargo and OpenSSH (`sudo pacman -S rust openssh` on Arch Linux if needed).

From this project directory:

```sh
cargo install --path .
```

Make sure `~/.cargo/bin` is in your `PATH` (Arch's usual Rust setup handles this).

## Usage

```sh
hssh add       # Add a device interactively
hssh           # Select a device with arrow keys and Enter
hssh list      # List saved devices
hssh remove    # Remove a device
hssh mypi      # Connect directly to the alias "mypi"
```

Devices are saved in `~/.config/hssh/hosts.toml` (or `$XDG_CONFIG_HOME/hssh/hosts.toml`).
SSH authentication and host verification are handled by OpenSSH. No passwords are saved by hssh.
