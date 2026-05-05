use crate::models::tick::Tick;
use futures_util::StreamExt;
use tokio::sync::mpsc;
use tokio_tungstenite::connect_async;

// Spawns a tokio task that connects to Binance and forwards ticks through a channel
// Returns the receiving end of the channel — the signal engine reads from this
pub async fn start_stream(
    symbol: String,
    ws_url: String,
) -> Result<mpsc::Receiver<Tick>, anyhow::Error> {
    // Build the stream URL — e.g. wss://stream.binance.com:9443/ws/btcusdt@kline_1m
    let url = format!("{}/{}@kline_1m", ws_url, symbol.to_lowercase());

    // Create a channel — sender stays in the task, receiver goes to the caller
    // 100 is the buffer size — if the engine falls behind, up to 100 ticks queue up
    let (tick_tx, tick_rx) = mpsc::channel::<Tick>(100);

    // Connect to Binance Websocket
    let (ws_stream, _) = connect_async(&url).await?;
    tracing::info!("Connected to Binance stream for {}", symbol);

    // Split into read/write halves — we only need to read
    let (_, mut read) = ws_stream.split();

    // Spawn a background task — this runs concurrently with everything else
    tokio::spawn(async move {
        while let Some(msg) = read.next().await {
            match msg {
                Ok(msg) if msg.is_text() => {
                    let text = msg.to_text().unwrap_or("");
                    // Deserialize the JSON into a Tick
                    match serde_json::from_str::<Tick>(text) {
                        Ok(tick) => {
                            // Only process closed candles — x: true means the candle is complete
                            if tick.k.x {
                                if tick_tx.send(tick).await.is_err() {
                                    // Receiver was dropped — engine shut down, stop the stream
                                    break;
                                }
                            }
                        }
                        Err(e) => tracing::warn!("Failed to parse tick: {}", e),
                    }
                }
                Err(e) => {
                    tracing::error!("Websocket error: {}", e);
                    break;
                }
                _ => {}
            }
        }
        tracing::warn!("Stream ended for {}", symbol);
    });

    Ok(tick_rx)
}
