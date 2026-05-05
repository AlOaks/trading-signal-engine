pub async fn fetch_seed_prices(symbol: &str, limit: u32) -> Result<Vec<f64>, anyhow::Error> {
    let url = format!(
        "https://api.binance.com/api/v3/klines?symbol={}&interval=1m&limit={}",
        symbol, limit
    );

    let response = reqwest::get(&url)
        .await?
        .json::<Vec<Vec<serde_json::Value>>>()
        .await?;

    // Each candle is an array — index 4 is the closing price
    let prices = response
        .iter()
        .map(|candle| {
            candle[4]
                .as_str()
                .unwrap_or("0")
                .parse::<f64>()
                .unwrap_or(0.0)
        })
        .collect();

    Ok(prices)
}
