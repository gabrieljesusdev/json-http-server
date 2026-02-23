use clap::Parser;

use crate::models::{CliArgs, Commands};

mod files_manager;
mod http_server;
mod models;

#[tokio::main]
async fn main() {
    let args = CliArgs::parse();

    match &args.command {
        Some(Commands::Start {
            routes_file,
            port,
            host,
        }) => {
            http_server::start_server(routes_file, port, host).await;
        }
        None => {
            println!("No command provided. Use --help for more information.");
            return;
        }
    }
}
