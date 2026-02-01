mod cli;
mod coingecko;
mod contracts;
mod helper;
mod output;

use {
    alloy::{
        primitives::U256,
        providers::{Provider, ProviderBuilder},
    },
    clap::Parser,
    futures::{StreamExt, stream},
    output::{CsvRow, Output, VestedAmount},
};

#[tokio::main]
async fn main() {
    let args = cli::Arguments::parse();
    println!("rpc: {}", args.rpc_url);
    println!("output_path: {:?}", args.output_file);
    println!("from: {}", args.start_date);
    println!("to: {}", args.end_date);
    println!("vcow claims: {:?}", args.vcow_vesting_claims);
    println!("cow claims: {:?}", args.cow_vesting_claims);

    let output = Output::new(
        args.output_file,
        &args.vcow_vesting_claims,
        &args.cow_vesting_claims,
    );
    let rpc = ProviderBuilder::new().connect_http(args.rpc_url).erased();

    let vcow = contracts::VCOW::new(contracts::VCOW_ADDRESS, rpc.clone());
    let cow_allocation_module =
        contracts::CowVestingModule::new(contracts::COW_VESTING_MODULE_ADDRESS, rpc.clone());

    let prices =
        coingecko::fetch_prices(args.start_date, args.end_date, args.coingecko_api_key).await;

    let days = args
        .start_date
        .iter_days()
        .take_while(|date| date <= &args.end_date);

    stream::iter(days)
        .map(|day| {
            let rpc = rpc.clone();
            let vcow = vcow.clone();
            let cow_allocation_module = cow_allocation_module.clone();
            let vcow_vesting_claims = args.vcow_vesting_claims.clone();
            let cow_vesting_claims = args.cow_vesting_claims.clone();
            let prices = prices.clone();

            async move {
                // find block closest to the target day
                let unix_timestamp = day.and_time(Default::default()).and_utc().timestamp() as u64;
                let block_number = helper::block_with_timestamp(unix_timestamp, rpc.clone()).await;

                // check various vcow vesting schedules at that block concurrently
                let vcow_futures = vcow_vesting_claims.iter().cloned().map(|owner| {
                    let vcow = vcow.clone();
                    async move {
                        let total_vested = vcow
                            .cumulativeVestedBalance(owner)
                            .block(block_number.into())
                            .call()
                            .await
                            .unwrap_or_default();
                        VestedAmount {
                            owner,
                            amount: total_vested,
                        }
                    }
                });

                // check various cow vesting schedules at that block concurrently
                let cow_futures = cow_vesting_claims.iter().cloned().map(|owner| {
                    let cow_allocation_module = cow_allocation_module.clone();
                    async move {
                        let claimable = cow_allocation_module
                            .claimableCow(owner)
                            .block(block_number.into())
                            .call()
                            .await
                            .unwrap_or_default();
                        let already_claimed = cow_allocation_module
                            .allocation(owner)
                            .block(block_number.into())
                            .call()
                            .await
                            .map(|allocation| allocation._1)
                            .unwrap_or_default()
                            .to::<U256>();

                        let amount = claimable + already_claimed;

                        VestedAmount { owner, amount }
                    }
                });

                // check all vesting schedules concurrently
                let (vcow_results, cow_results) = futures::join!(
                    futures::future::join_all(vcow_futures),
                    futures::future::join_all(cow_futures)
                );

                let mut row = CsvRow::new(day);
                row.vested_vcow.extend(vcow_results);
                row.vested_cow.extend(cow_results);
                row.price = *prices.get(&day).unwrap_or(&0.);
                row
            }
        })
        .buffered(50)
        .for_each(|row| async {
            output.add_row(row);
        })
        .await;

    // finish output (i.e. write to CSV if that was configured)
    output.finish().await;
}
