use clap::{Parser, Subcommand};
use soju::{
    check_compatibility, doctor, install_compatibility, CompatibilityReport, InstallOptions,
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
    }

    Ok(())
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
