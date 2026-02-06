mod cli;
mod client;
mod output;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Output};

use crate::output::print_table;
use client::SolanaClient;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Cli::parse();
    println!("RPC URL: {}", args.rpc_url);
    println!("Limit: {}", args.limit);
    println!("Output: {:?}", args.output);

    let solana_client = SolanaClient::new(&args.rpc_url)?;

    SolanaClient::health(&solana_client)?;

    let acc = solana_client.fetch_top_accounts(args.limit).await?;

    print_table(acc, Output::Table);

    Ok(())
}
