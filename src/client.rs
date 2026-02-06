use std::str::FromStr;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;

#[derive(Deserialize, Debug)]
pub struct RpcResponse {
    result: RpcResult,
}
#[derive(Deserialize, Debug)]
struct RpcResult {
    value: Vec<AccountData>,
}
#[derive(Deserialize, Debug)]
struct AccountData {
    address: String,
    lamports: u64,
}

pub struct SolanaClient {
    client: RpcClient,
}
#[derive(Debug, Serialize)]
pub struct AccountInfo {
    pub address: Pubkey,
    pub lamports: u64,
}
pub enum Commitment {
    Processed,
    Confirmed,
    Finalized,
}

impl SolanaClient {
    pub fn new(rpc_url: &str) -> Result<Self> {
        let client = RpcClient::new(rpc_url.to_string());
        Ok(Self { client })
    }

    pub fn health(&self) -> Result<()> {
        self.client.get_health()?;
        println!("All ok good");
        Ok(())
    }
    // TODO: Implement fetch_top_accounts
    // This should call getLargestAccounts RPC method
    pub async fn fetch_top_accounts(&self, limit: usize) -> Result<Vec<AccountInfo>> {
        let mock_data = vec![
            (
                "9B5XszUGdMaxCZ7uSQhPzdks5ZQSmWxrmzCSvtJ6Ns6g",
                5_000_000_000_000,
            ), // 5000 SOL
            (
                "CuieVDEDtLo7FypA9SbLM9saXFdb1dsshEkyErMqkRQq",
                3_500_000_000_000,
            ), // 3500 SOL
            (
                "GvJv1JLT4VFqbZt6JEJvNxVy6JKwmMJbjNdJf1hJL8Zn",
                2_800_000_000_000,
            ), // 2800 SOL
               // ... more accounts
        ];

        let accounts = mock_data
            .into_iter()
            .take(limit)
            .filter_map(|(address_str, lamports)| {
                Pubkey::from_str(&address_str)
                    .ok()
                    .map(|address| AccountInfo { address, lamports })
            })
            .collect();

        Ok(accounts)
    }
}
