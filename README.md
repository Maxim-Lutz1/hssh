
# hssh

A lightweight, interactive SSH host manager for Linux and Windows.

Organize your servers and connect with a clean terminal interface.

## Features

- Interactive terminal interface
- Add, remove and list SSH hosts
- Connect directly using host aliases
- Cross-platform configuration
- Uses native OpenSSH
- No passwords stored

## Requirements

- Rust / Cargo
- OpenSSH Client

### Linux (Arch)

```bash
sudo pacman -S rust openssh
```

### Windows

Install Rust using rustup and enable the OpenSSH Client.

Check OpenSSH:

```powershell
ssh -V
```

## Installation

Clone the repository:

```bash
git clone https://github.com/Maxim-Lutz1/hssh.git
cd hssh
```

Install:

```bash
cargo install --path .
```

## Usage

```bash
hssh add
hssh
hssh list
hssh remove
hssh mypi
hssh help
```

## Configuration

Linux:

```text
~/.config/hssh/hosts.toml
```

Windows:

```text
%APPDATA%\hssh\hosts.toml
```

SSH authentication and host verification are handled by OpenSSH.

No passwords are saved by hssh.

## License

MIT
