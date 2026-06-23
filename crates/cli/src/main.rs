use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use soju::{
    check_compatibility, create_bottle, doctor, install_compatibility, list_bottles,
    CompatibilityReport, CreateBottleOptions, InstallOptions, SyncMode, WindowsVersion,
};

#[derive(Debug, Parser)]
#[command(name = "soju")]
#[command(about = "Core tooling for the Soju macOS Windows-game compatibility layer")]
struct Args {
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Inspect the host system and Soju paths.
    Doctor,

    /// Check whether the base compatibility layer is installed.
    Check,

    /// Install missing base compatibility-layer components.
    Install {
        /// Print the install plan without running commands.
        #[arg(long)]
        dry_run: bool,

        /// Do not attempt to install Rosetta 2.
        #[arg(long)]
        no_rosetta: bool,

        /// Do not install Homebrew-managed components.
        #[arg(long)]
        no_homebrew_components: bool,
    },

    /// Manage Wine bottles/prefixes.
    Bottle {
        #[command(subcommand)]
        command: BottleCommand,
    },
}

#[derive(Debug, Subcommand)]
enum BottleCommand {
    /// Create a new Wine bottle and initialize its prefix.
    Create {
        name: String,

        /// Windows version to configure in the bottle.
        #[arg(long, default_value_t = WindowsVersion::Win10)]
        windows_version: WindowsVersion,

        /// Wine synchronization mode to store for launches.
        #[arg(long, default_value_t = SyncMode::Msync)]
        sync: SyncMode,

        /// Custom Wine binary path to use instead of auto-detected Wine.
        #[arg(long)]
        runtime: Option<PathBuf>,

        /// Directory where the bottle folder should be created.
        #[arg(long)]
        root: Option<PathBuf>,

        /// Bottle-level environment variable, in KEY=VALUE form. Can be repeated.
        #[arg(long = "env", value_name = "KEY=VALUE")]
        env: Vec<String>,
    },

    /// List known bottles.
    List,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let args = Args::parse();

    match args.command {
        Command::Doctor => {
            let report = doctor().await?;
            if args.json {
                print_json(serde_json::to_value(&report)?)?;
            } else {
                println!("Host");
                println!("  OS: {}", report.host.os);
                println!(
                    "  macOS: {}",
                    report.host.macos_version.as_deref().unwrap_or("unknown")
                );
                println!("  Architecture: {}", report.host.architecture);
                println!("  Apple Silicon: {}", yes_no(report.host.is_apple_silicon));
                println!("  Rosetta 2: {}", yes_no(report.host.rosetta_installed));
                println!(
                    "  Homebrew: {}",
                    report
                        .host
                        .homebrew
                        .as_ref()
                        .map(|path| path.display().to_string())
                        .unwrap_or_else(|| "missing".to_owned())
                );
                println!();
                println!("Paths");
                println!("  Data: {}", report.paths.data_dir.display());
                println!("  Config: {}", report.paths.config_dir.display());
                println!("  Cache: {}", report.paths.cache_dir.display());
            }
        }
        Command::Check => {
            let report = check_compatibility().await?;
            if args.json {
                print_json(serde_json::to_value(&report)?)?;
            } else {
                print_compatibility_report(&report);
            }
        }
        Command::Install {
            dry_run,
            no_rosetta,
            no_homebrew_components,
        } => {
            let report = install_compatibility(InstallOptions {
                dry_run,
                install_rosetta: !no_rosetta,
                install_homebrew_components: !no_homebrew_components,
            })
            .await?;

            if args.json {
                print_json(serde_json::to_value(&report)?)?;
            } else if report.plan.is_empty() {
                println!("Compatibility layer is already installed.");
            } else {
                println!("Install plan:");
                for step in &report.plan.steps {
                    println!("  - {}", step.description);
                    match &step.command {
                        Some(command) => println!("    command: {}", command.display()),
                        None => println!("    manual action required"),
                    }
                }

                if dry_run {
                    println!();
                    println!("Dry run only; no commands were executed.");
                } else {
                    println!();
                    println!("Results:");
                    for result in &report.results {
                        println!("  - {:?}: {:?}", result.component, result.outcome);
                        if let Some(stderr) = &result.stderr {
                            if !stderr.is_empty() {
                                println!("    {}", stderr);
                            }
                        }
                    }

                    if let Some(after) = &report.after {
                        println!();
                        print_compatibility_report(after);
                    }
                }
            }
        }
        Command::Bottle { command } => match command {
            BottleCommand::Create {
                name,
                windows_version,
                sync,
                runtime,
                root,
                env,
            } => {
                let bottle = create_bottle(CreateBottleOptions {
                    name,
                    windows_version,
                    sync,
                    runtime_path: runtime,
                    bottle_root: root,
                    environment: parse_env(env)?,
                })
                .await?;
                if args.json {
                    print_json(serde_json::to_value(&bottle)?)?;
                } else {
                    println!("Created bottle `{}`", bottle.name);
                    println!("  id: {}", bottle.id);
                    println!("  path: {}", bottle.path.display());
                    println!("  prefix: {}", bottle.prefix_path.display());
                    if let Some(version) = &bottle.runtime.version {
                        println!("  wine: {}", version);
                    }
                }
            }
            BottleCommand::List => {
                let bottles = list_bottles()?;
                if args.json {
                    print_json(serde_json::to_value(&bottles)?)?;
                } else if bottles.is_empty() {
                    println!("No bottles found.");
                } else {
                    for bottle in bottles {
                        println!("{}\t{}\t{}", bottle.id, bottle.name, bottle.path.display());
                    }
                }
            }
        },
    }

    Ok(())
}

fn parse_env(values: Vec<String>) -> Result<BTreeMap<String, String>, std::io::Error> {
    let mut env = BTreeMap::new();
    for value in values {
        let Some((key, raw_value)) = value.split_once('=') else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("environment value `{value}` must be in KEY=VALUE form"),
            ));
        };

        if key.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("environment value `{value}` has an empty key"),
            ));
        }

        env.insert(key.to_owned(), raw_value.to_owned());
    }
    Ok(env)
}

fn print_json(value: serde_json::Value) -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

fn print_compatibility_report(report: &CompatibilityReport) {
    println!("Compatibility layer ready: {}", yes_no(report.ready));
    for component in &report.components {
        println!("  - {}: {:?}", component.name, component.state);
        if let Some(path) = &component.detected_path {
            println!("    path: {}", path.display());
        }
        if let Some(message) = &component.message {
            println!("    note: {}", message);
        }
    }
}

fn yes_no(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}
