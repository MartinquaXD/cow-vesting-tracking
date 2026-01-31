use {
    alloy::providers::{DynProvider, Provider},
    futures::join,
};

/// Does a binary search over all blocks to find the one with the closest timestamp.
/// Logic taken from cast.
pub async fn block_with_timestamp(ts_target: u64, provider: DynProvider) -> u64 {
    let last_block_num = provider.get_block_number().await.unwrap();

    let (ts_block_latest, ts_block_1) = join!(
        timestamp_of_block(last_block_num, &provider),
        timestamp_of_block(1, &provider)
    );

    if ts_block_latest < ts_target {
        // If the most recent block's timestamp is below the target, return it
        last_block_num
    } else if ts_block_1 > ts_target {
        // If the target timestamp is below block 1's timestamp, return that
        1
    } else {
        // Otherwise, find the block that is closest to the timestamp
        let mut low_block = 1_u64; // block 0 has a timestamp of 0: https://github.com/ethereum/go-ethereum/issues/17042#issuecomment-559414137
        let mut high_block = last_block_num;
        let mut matching_block = None;
        while high_block > low_block && matching_block.is_none() {
            // Get timestamp of middle block (this approach to avoids overflow)
            let high_minus_low_over_2 = high_block
                .checked_sub(low_block)
                .unwrap()
                .checked_div(2_u64)
                .unwrap();
            let mid_block = high_block.checked_sub(high_minus_low_over_2).unwrap();
            let ts_mid_block = timestamp_of_block(mid_block, &provider).await;

            // Check if we've found a match or should keep searching
            if ts_mid_block == ts_target {
                matching_block = Some(mid_block)
            } else if high_block.checked_sub(low_block).unwrap() == 1_u64 {
                // The target timestamp is in between these blocks. This rounds to the
                // highest block if timestamp is equidistant between blocks
                let (ts_high, ts_low): (u64, u64) = join!(
                    timestamp_of_block(high_block, &provider),
                    timestamp_of_block(low_block, &provider),
                );
                let high_diff = ts_high.checked_sub(ts_target).unwrap();
                let low_diff = ts_target.checked_sub(ts_low).unwrap();
                let is_low = low_diff < high_diff;
                matching_block = if is_low {
                    Some(low_block)
                } else {
                    Some(high_block)
                }
            } else if ts_mid_block < ts_target {
                low_block = mid_block;
            } else {
                high_block = mid_block;
            }
        }
        matching_block.unwrap_or(low_block)
    }
}

async fn timestamp_of_block(block: u64, provider: &DynProvider) -> u64 {
    provider
        .get_block(block.into())
        .await
        .unwrap()
        .unwrap()
        .header
        .inner
        .timestamp
}
