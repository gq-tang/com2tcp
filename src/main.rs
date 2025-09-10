use clap::{Parser, Subcommand};
use com2tcp::client::transform as client;
use com2tcp::server::transform as server;

#[derive(Parser)]
#[command(name = "com2tcp", author, version)]
#[command(about="com2tcp is a tool for serial to tcp or tcp to serial",long_about=None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Client {
        #[arg(short, long)]
        cfg: Option<String>,
        #[arg(short, long)]
        verbose: Option<bool>,
    },
    Server {
        #[arg(short, long)]
        cfg: Option<String>,
        #[arg(short, long)]
        verbose: Option<bool>,
    },
}

#[tokio::main]
async fn main() {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    match cli.command {
        Commands::Client { cfg, verbose } => {
            let cfg_path = cfg.unwrap_or("config/client/config.toml".to_string());
            let verbose = verbose.unwrap_or(false);
            if let Err(e) = client::run(&cfg_path, verbose).await {
                println!("{}", e);
                return;
            }
        }
        Commands::Server { cfg, verbose } => {
            let cfg_path = cfg.unwrap_or("config/server/config.toml".to_string());
            let verbose = verbose.unwrap_or(false);
            if let Err(e) = server::run(&cfg_path, verbose).await {
                println!("{}", e);
                return;
            }
        }
    }
}
