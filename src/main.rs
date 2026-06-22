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
    /// Run the default application inside a prefix
    Run {
        /// Prefix name
        prefix: String,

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
        Commands::Run { prefix, args } => {
            info!("run prefix={prefix} args={args:?}");
        }
        Commands::Shell { prefix } => {
            info!("shell prefix={prefix}");
        }
        Commands::Stop { prefix } => {
            info!("stop prefix={prefix}");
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
