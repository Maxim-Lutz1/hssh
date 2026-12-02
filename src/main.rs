
use dialoguer::{theme::ColorfulTheme, Confirm, Input, Select};
use serde::{Deserialize, Serialize};
use std::{
    env,
    error::Error,
    fs,
    io,
    path::PathBuf,
    process::{Command, ExitCode},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Host {
    name: String,
    address: String,
    user: String,
    #[serde(default = "default_port")]
    port: u16,
}

fn default_port() -> u16 {
    22
}

#[derive(Default, Serialize, Deserialize)]
struct Config {
    #[serde(default)]
    hosts: Vec<Host>,
}

fn config_path() -> Result<PathBuf, Box<dyn Error>> {
    let base = dirs::config_dir()
        .ok_or("Could not determine configuration directory")?;

    Ok(base.join("hssh").join("hosts.toml"))
}

fn load() -> Result<Config, Box<dyn Error>> {
    let path = config_path()?;

    match fs::read_to_string(path) {
        Ok(contents) => Ok(toml::from_str(&contents)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            Ok(Config::default())
        }
        Err(e) => Err(e.into()),
    }
}

fn save(config: &Config) -> Result<(), Box<dyn Error>> {
    let path = config_path()?;

    fs::create_dir_all(
        path.parent().ok_or("Invalid configuration path")?
    )?;

    let data = toml::to_string_pretty(config)?;
    fs::write(path, data)?;

    Ok(())
}

fn add(config: &mut Config) -> Result<(), Box<dyn Error>> {
    let name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Device name (alias)")
        .interact_text()?;

    if name.trim().is_empty()
        || name.chars().any(char::is_whitespace)
        || ["add", "remove", "list", "help"].contains(&name.as_str())
    {
        return Err(
            "Alias must be nonempty, contain no spaces, and not be a reserved command".into()
        );
    }

    if config.hosts.iter().any(|h| h.name == name) {
        return Err("This alias already exists".into());
    }

    let address: String = Input::new()
        .with_prompt("IP address or hostname")
        .interact_text()?;

    let default_user = env::var("USERNAME")
        .or_else(|_| env::var("USER"))
        .unwrap_or_else(|_| "pi".into());

    let user: String = Input::new()
        .with_prompt("SSH username")
        .default(default_user)
        .interact_text()?;

    let port: u16 = Input::new()
        .with_prompt("SSH port")
        .default(22)
        .interact_text()?;

    if address.trim().is_empty()
        || address.starts_with('-')
        || address.chars().any(char::is_whitespace)
        || user.trim().is_empty()
        || user.starts_with('-')
        || user.chars().any(char::is_whitespace)
        || port == 0
    {
        return Err("Invalid address, username, or port".into());
    }

    config.hosts.push(Host {
        name: name.clone(),
        address,
        user,
        port,
    });

    save(config)?;

    println!("Added {name}.");

    Ok(())
}

fn remove(config: &mut Config) -> Result<(), Box<dyn Error>> {
    if config.hosts.is_empty() {
        println!("No devices saved.");
        return Ok(());
    }

    let names: Vec<&str> = config.hosts
        .iter()
        .map(|h| h.name.as_str())
        .collect();

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Remove which device?")
        .items(&names)
        .default(0)
        .interact_opt()?;

    if let Some(index) = selection {
        if Confirm::new()
            .with_prompt(format!(
                "Really remove {}?",
                config.hosts[index].name
            ))
            .default(false)
            .interact()?
        {
            let host = config.hosts.remove(index);

            save(config)?;

            println!("Removed {}.", host.name);
        }
    }

    Ok(())
}

fn list(config: &Config) {
    if config.hosts.is_empty() {
        println!("No devices saved. Run: hssh add");
        return;
    }

    for host in &config.hosts {
        println!(
            "{:<18} {}@{}:{}",
            host.name,
            host.user,
            host.address,
            host.port
        );
    }
}

fn connect(host: &Host) -> Result<ExitCode, Box<dyn Error>> {
    println!(
        "Connecting to {} ({}@{}:{})...",
        host.name,
        host.user,
        host.address,
        host.port
    );

    let ssh = if cfg!(windows) {
        "ssh.exe"
    } else {
        "ssh"
    };

    let status = Command::new(ssh)
        .arg("-p")
        .arg(host.port.to_string())
        .arg("-l")
        .arg(&host.user)
        .arg("--")
        .arg(&host.address)
        .status()?;

    Ok(ExitCode::from(
        status.code().unwrap_or(1).clamp(0, 255) as u8
    ))
}

fn interactive(config: &Config) -> Result<ExitCode, Box<dyn Error>> {
    if config.hosts.is_empty() {
        println!("No devices saved. Run: hssh add");
        return Ok(ExitCode::SUCCESS);
    }

    let items: Vec<String> = config.hosts
        .iter()
        .map(|h| {
            format!(
                "{}  ({}@{}:{})",
                h.name,
                h.user,
                h.address,
                h.port
            )
        })
        .collect();

    let selected = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("hssh — select a device (Esc to quit)")
        .items(&items)
        .default(0)
        .interact_opt()?;

    match selected {
        Some(index) => connect(&config.hosts[index]),
        None => Ok(ExitCode::SUCCESS),
    }
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let mut config = load()?;
    let args: Vec<String> = env::args().skip(1).collect();

    match args.as_slice() {
        [] => interactive(&config),

        [command] if command == "add" => {
            add(&mut config)?;
            Ok(ExitCode::SUCCESS)
        }

        [command] if command == "remove" => {
            remove(&mut config)?;
            Ok(ExitCode::SUCCESS)
        }

        [command] if command == "list" => {
            list(&config);
            Ok(ExitCode::SUCCESS)
        }

        [command] if command == "help"
            || command == "--help"
            || command == "-h" =>
        {
            println!(
                "hssh [add|remove|list|help|ALIAS]\n\
                 Run without arguments for an interactive menu."
            );

            Ok(ExitCode::SUCCESS)
        }

        [alias] => {
            match config.hosts.iter().find(|h| &h.name == alias) {
                Some(host) => connect(host),
                None => Err(
                    format!(
                        "Unknown device '{alias}'. Run 'hssh list' or 'hssh add'."
                    ).into()
                ),
            }
        }

        _ => Err("Too many arguments. Run 'hssh help'.".into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("hssh: {error}");
            ExitCode::FAILURE
        }
    }
}
