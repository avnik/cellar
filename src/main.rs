use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::{debug, info};

use cellar::{commands, config};

#[derive(Parser, Debug)]
#[command(
    name = "cellar",
    version,
    about = "CLI launcher for wine prefixes",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Increase verbosity (-v, -vv)
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Send SIGTERM to processes associated with a prefix
    Kill {
        /// Prefix name
        prefix: String,

        /// Send SIGKILL instead of SIGTERM
        #[arg(short = '9')]
        force: bool,
    },
    Ps {
        /// Prefix name
        prefix: String,

        /// Arguments passed to system ps
        #[arg(last = true)]
        args: Vec<String>,
    },
    Run {
        /// Prefix name
        prefix: String,

        /// Select a configured application variant
        #[arg(long)]
        variant: Option<String>,

        /// Arguments passed to the application
        #[arg(last = true)]
        args: Vec<String>,
    },

    /// Spawn a shell inside the prefix environment
    Shell {
        /// Prefix name
        prefix: String,
    },

    /// Stop all wine processes in the prefix (wineboot -k)
    Stop {
        /// Prefix name
        prefix: String,
    },

    /// Run winetricks for the prefix
    Tricks {
        /// Prefix name
        prefix: String,

        /// Winetricks verbs
        tricks: Vec<String>,
    },

    /// Show information about a prefix
    Info {
        /// Prefix name
        prefix: String,
    },

    /// List known prefixes
    List,
}

fn init_tracing(verbosity: u8) {
    let filter = match verbosity {
        0 => "info",
        1 => "debug",
        _ => "trace",
    };

    tracing_subscriber::fmt().with_env_filter(filter).init();
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    init_tracing(cli.verbose);

    debug!("parsed cli: {:?}", cli);

    let configs = config::load_configs(None)?;

    debug!("loaded {} config layers", configs.len());
    for (idx, cfg) in configs.iter().enumerate() {
        debug!("config layer #{idx}: {cfg:#?}");
    }

    let merged = config::merge_all(configs);
    debug!("merged config: {merged:#?}");

    let config = config::validate_and_resolve(merged, config::CliOverrides {})?;
    debug!("validated config: {config:#?}");

    match cli.command {
        Commands::Kill { prefix, force } => {
            let prefix_config = config.prefixes.get(&prefix).ok_or_else(|| {
                anyhow::anyhow!(
                    "unknown prefix '{}'; configured prefixes: {}",
                    prefix,
                    config
                        .prefixes
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
            let pids =
                commands::kill::kill_prefix_processes(prefix_config.layout.wineprefix(), force)?;
            info!(
                "sent {} to {} processes for prefix '{}'",
                if force { "SIGKILL" } else { "SIGTERM" },
                pids.len(),
                prefix
            );
        }
        Commands::Ps { prefix, args } => {
            let prefix_config = config.prefixes.get(&prefix).ok_or_else(|| {
                anyhow::anyhow!(
                    "unknown prefix '{}'; configured prefixes: {}",
                    prefix,
                    config
                        .prefixes
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
            let prefix_path = prefix_config.layout.wineprefix();
            let status = commands::ps::run_ps(prefix_path, &args)?;
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
        Commands::Run {
            prefix,
            variant,
            args,
        } => {
            let prefix_config = config.prefixes.get(&prefix).ok_or_else(|| {
                anyhow::anyhow!(
                    "unknown prefix '{}'; configured prefixes: {}",
                    prefix,
                    config
                        .prefixes
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
            let runtime = cellar::runtime::prepare_runtime(prefix_config)?;
            let mut command = commands::run::build_run_command(
                &runtime,
                prefix_config,
                variant.as_deref(),
                &args,
            )?;
            let status = command.status()?;
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
        Commands::Shell { prefix } => {
            let prefix_config = config.prefixes.get(&prefix).ok_or_else(|| {
                anyhow::anyhow!(
                    "unknown prefix '{}'; configured prefixes: {}",
                    prefix,
                    config
                        .prefixes
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
            let runtime = cellar::runtime::prepare_runtime(prefix_config)?;
            let shell = std::env::var_os("SHELL").map(std::path::PathBuf::from);
            let status = commands::shell::run_shell_command(
                &runtime,
                shell,
                &prefix_config.name,
                prefix_config.wine.config.winetricks.clone(),
            )?;
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
        Commands::Stop { prefix } => {
            let prefix_config = config.prefixes.get(&prefix).ok_or_else(|| {
                anyhow::anyhow!(
                    "unknown prefix '{}'; configured prefixes: {}",
                    prefix,
                    config
                        .prefixes
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
            let runtime = cellar::runtime::prepare_runtime(prefix_config)?;
            let mut wineboot = commands::stop::build_stop_command(&runtime, prefix_config);
            let wineboot_status = wineboot.status()?;
            if !wineboot_status.success() {
                std::process::exit(wineboot_status.code().unwrap_or(1));
            }
            let mut wineserver = commands::stop::build_wineserver_stop_command(&runtime);
            let wineserver_status = wineserver.status()?;
            if !wineserver_status.success() {
                std::process::exit(wineserver_status.code().unwrap_or(1));
            }
        }
        Commands::Tricks { prefix, tricks } => {
            info!("tricks prefix={prefix} tricks={tricks:?}");
        }
        Commands::Info { prefix } => {
            info!("info prefix={prefix}");
        }
        Commands::List => {
            let text = commands::list::render_list(&config);
            print!("{text}");
        }
    }

    Ok(())
}
