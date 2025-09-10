use clap::Parser;
use com2tcp::server::transform;

#[derive(Parser)]
struct Cli {
    #[arg(short, long)]
    cfg: Option<String>,
    #[arg(short, long)]
    verbose: Option<bool>,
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
    let cfg_path = cli.cfg.unwrap_or("config.toml".to_string());
    let verbose = cli.verbose.unwrap_or(false);
    if let Err(e) = transform::run(&cfg_path, verbose).await {
        println!("{}", e);
    }
}
