use clap::{Parser, Subcommand};
use gemini_account_switcher_rs::{mcp_server, watcher};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the MCP server for Gemini CLI slash commands
    Mcp,
    /// Start the background log watcher and auto-switcher
    Watch,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Mcp => {
            mcp_server::run().await?;
        }
        Commands::Watch => {
            watcher::run().await?;
        }
    }

    Ok(())
}
