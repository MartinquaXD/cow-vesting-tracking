use {
    chrono::NaiveDate,
    futures::{StreamExt, stream},
    std::{collections::HashMap, sync::Arc},
    url::Url,
};

pub async fn fetch_prices(
    start: NaiveDate,
    end: NaiveDate,
    api_key: Arc<str>,
) -> Arc<HashMap<NaiveDate, f64>> {
    let client = reqwest::Client::new();

    let days: Vec<NaiveDate> = start
        // don't start before token creation date
        .max(NaiveDate::from_ymd_opt(2022, 3, 26).unwrap())
        .iter_days()
        .take_while(|date| date <= &end)
        .collect();

    let ranges = days
        .chunks(150)
        .map(|chunk| (chunk.first().unwrap(), chunk.last().unwrap()));

    let prices = stream::iter(ranges)
        .map(|(start, end)| {
            let client = client.clone();
            let api_key = api_key.clone();

            async move {
                let mut url = Url::parse(
                    "https://pro-api.coingecko.com/api/v3/coins/cow-protocol/ohlc/range",
                )
                .unwrap();
                url.query_pairs_mut()
                    .append_pair("vs_currency", "eur")
                    .append_pair("from", &start.to_string())
                    .append_pair("to", &end.to_string())
                    .append_pair("interval", "daily");

                client
                    .get(url)
                    .header("x-cg-pro-api-key", api_key.as_ref())
                    .send()
                    .await
                    .unwrap()
                    // timestamp, opening, highest, lowest, closing price
                    .json::<Vec<(u64, f64, f64, f64, f64)>>()
                    .await
                    .unwrap_or_default()
            }
        })
        .buffer_unordered(10)
        .fold(
            HashMap::<NaiveDate, f64>::new(),
            |mut agg, prices| async move {
                for (timestamp, _opening, _highest, lowest, _closing) in prices {
                    let date = chrono::DateTime::from_timestamp_millis(timestamp as i64)
                        .unwrap()
                        .naive_utc()
                        .date();
                    agg.insert(date, lowest);
                }
                agg
            },
        )
        .await;
    Arc::new(prices)
}
