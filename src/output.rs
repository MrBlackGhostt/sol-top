use crate::cli::Output;
use crate::client::AccountInfo;
use anyhow::Result; //What this do ??
use comfy_table::{self, Table};
use serde::Serialize;

#[derive(Serialize)]
struct JsonAccount {
    rank: usize,
    address: String,
    lamports: u64,
    sol: f64,
}

fn lamports_to_sol(lamports: u64) -> f64 {
    lamports as f64 / 1_000_000_000.0
}

pub fn print_table(accounts: Vec<AccountInfo>, format: Output) -> Result<()> {
    let accounts_format: Vec<JsonAccount> = accounts
        .into_iter()
        .enumerate() // Gives (index, AccountInfo)
        .map(|(i, account)| JsonAccount {
            rank: i + 1, // Start from 1, not 0
            address: account.address.to_string(),
            lamports: account.lamports,
            sol: lamports_to_sol(account.lamports),
        })
        .collect();

    match format {
        Output::Table => format_as_table(&accounts_format)?,
        _ => (), // TODO: Implement JSON and CSV formats
    }

    Ok(())
}
fn format_as_table(accounts: &[JsonAccount]) -> Result<()> {
    let mut table = Table::new();

    table.set_header(vec!["Rank", "Address", "Balance (SOL)"]);

    for acc in accounts {
        table.add_row(vec![
            acc.rank.to_string(),
            acc.address.clone(),
            format!("{:.2}", acc.sol),
        ]);
    }
    println!("{}", table);
    Ok(())
}
