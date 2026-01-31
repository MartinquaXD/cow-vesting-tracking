use {
    alloy::primitives::Address,
    chrono::{NaiveDate, Utc},
    clap::Parser,
    std::{path::PathBuf, sync::Arc},
    url::Url,
};

#[derive(Parser, Debug)]
pub(crate) struct Arguments {
    /// RPC used to query the blockchain. Needs to be an archive node
    /// when analysing old historic data. (ethereum mainnet)
    #[arg(env, short, long)]
    pub rpc_url: Url,

    /// When to start the analysis.
    #[arg(env, short, long, default_value_t = today())]
    pub start_date: NaiveDate,

    /// When to end the analysis.
    #[arg(env, short, long, default_value_t = today())]
    pub end_date: NaiveDate,

    /// Where to write the output CSV file. If this is not set results
    /// will be written to stdout.
    #[arg(env, short, long)]
    pub output_file: Option<PathBuf>,

    /// Addresses with cCoW token vesting claim you want to analyse (airdrop, or team allocation).
    #[arg(env, short, long, value_delimiter = ',')]
    pub vcow_vesting_claims: Vec<Address>,

    /// Addresses with CoW token vesting claims you want to analyse.
    #[arg(env, short, long, value_delimiter = ',')]
    pub cow_vesting_claims: Vec<Address>,

    /// Coingecko pro API key used to fetch historic prices.
    #[arg(env, long)]
    pub coingecko_api_key: Arc<str>,
}

fn today() -> NaiveDate {
    Utc::now().date_naive()
}
