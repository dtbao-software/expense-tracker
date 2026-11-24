use clap::Parser;
use expense_server::cli::{run, Cli};

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(message) = run(cli).await {
        eprintln!("Lỗi: {message}");
        std::process::exit(1);
    }
}
