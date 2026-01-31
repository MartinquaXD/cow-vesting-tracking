mod cli;
mod contracts;
mod helper;
mod output;

use alloy::providers::Provider;
use clap::Parser;
use output::Output;

use crate::output::{CsvRow, VestedAmount};

#[tokio::main]
async fn main() {
    let args = cli::Arguments::parse();
    println!("rpc: {}", args.rpc_url.to_string());
    println!("from: {}", args.start_date);
    println!("to: {}", args.end_date);
    println!("vcow claims: {:?}", args.vcow_vesting_claims);
    println!("cow claims: {:?}", args.cow_vesting_claims);

    let output = Output::new(args.output_file);
    let rpc = alloy::providers::ProviderBuilder::new()
        .connect_http(args.rpc_url)
        .erased();

    let vcow = contracts::VCOW::new(contracts::VCOW_ADDRESS, rpc.clone());
    let cow_allocation_module =
        contracts::CowVestingModule::new(contracts::COW_VESTING_MODULE_ADDRESS, rpc.clone());

    for day in args
        .start_date
        .iter_days()
        .take_while(|date| date <= &args.end_date)
    {
        // find block closest to the target day
        let unix_timestamp = day.and_time(Default::default()).and_utc().timestamp() as u64;
        let block_number = helper::block_with_timestamp(unix_timestamp, rpc.clone()).await;

        let mut row = CsvRow::new(day);

        // check various vesting schedules at that block
        for owner in args.vcow_vesting_claims.iter().cloned() {
            // query the total vested vcow claim of that owner at the given block
            let amount = vcow
                .cumulativeVestedBalance(owner)
                .block(block_number.into())
                .call()
                .await
                .unwrap();
            row.vested_vcow.push(VestedAmount{owner, amount});
        }

        for owner in args.cow_vesting_claims.iter().cloned() {
            // query the total vested cow claim of that owner at the given block
            let amount = cow_allocation_module
                .claimableCow(owner)
                .block(block_number.into())
                .call()
                .await
                .unwrap();
            row.vested_vcow.push(VestedAmount{owner, amount});
        }
    }
}
