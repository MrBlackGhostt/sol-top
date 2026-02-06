use clap::{Parser, ValueEnum};

#[derive(ValueEnum, Debug, Clone, Copy)]
pub enum Output {
    Table,
    Json,
    Csv,
}

#[derive(Parser)]
pub struct Cli {
    #[arg(short, long)]
    pub rpc_url: String,

    #[arg(short, long, default_value_t = 10)]
    pub limit: usize,

    #[arg(short, long, default_value = "table")]
    pub output: Output,
}
