use std::collections::HashMap;

use crate::{
    db::postgres::get_signals,
    engine,
    models::signal::{Action, SignalEvent, SignalRecord, WSAction},
    state::AppState,
};
use axum::{
    Json, Router,
    extract::{
        Query, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    routing::get,
};
use serde::Deserialize;
use tokio::{
    pin, select, spawn,
    sync::{
        broadcast::{self, Sender},
        mpsc, oneshot,
    },
};

#[derive(Deserialize)]
pub struct SignalQuery {
    pub symbol: Option<String>,
    pub limit: Option<i64>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/signals", get(list_signals))
        .route("/signals/ws", get(ws_signals))
        .route("/markets", get(list_markets))
        .route("/health", get(health))
        .with_state(state)
}

pub async fn list_signals(
    State(state): State<AppState>,
    Query(params): Query<SignalQuery>,
) -> Result<Json<Vec<SignalRecord>>, String> {
    get_signals(&state.pg_pool, params)
        .await
        .map(Json)
        .map_err(|e| e.to_string())
}

pub async fn list_markets() -> Result<Json<serde_json::Value>, String> {
    let response = reqwest::get("https://api.binance.com/api/v3/exchangeInfo")
        .await
        .map_err(|e| e.to_string())?
        .json::<serde_json::Value>()
        .await
        .map_err(|e| e.to_string())?;

    // Filter to only USDT pairs that are actively trading
    let symbols: Vec<serde_json::Value> = response["symbols"]
        .as_array()
        .unwrap_or(&vec![])
        .iter()
        .filter(|s| {
            s["quoteAsset"].as_str() == Some("USDT") && s["status"].as_str() == Some("TRADING")
        })
        .map(|s| {
            serde_json::json!({
                "symbol": s["symbol"],
                "baseAsset": s["baseAsset"],
            })
        })
        .collect();

    Ok(Json(serde_json::json!({ "markets": symbols })))
}

pub async fn ws_signals(
    State(state): State<AppState>,
    ws: WebSocketUpgrade,
) -> impl axum::response::IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(mut socket: WebSocket, state: AppState) {
    let (signal_tx, mut signal_rx) = mpsc::channel::<SignalEvent>(100);
    let mut cancel_map: HashMap<String, oneshot::Sender<()>> = HashMap::new();

    loop {
        select! {
            Some(Ok(msg)) = socket.recv() => {
                /* handle subscribe/unsubscribe */
                match msg {
                  Message::Text(text) => match serde_json::from_str::<WSAction>(&text) {
                        Ok(action) => {
                            match action.action {
                                Action::Subscribe => {
                                    let (cancel_tx, cancel_rx) = oneshot::channel();
                                    cancel_map.insert(action.symbol.clone(), cancel_tx);
                                    let tx = signal_tx.clone();

                                    let state_clone = state.clone();

                                    spawn(async move {
                                        let mut rx = start_stream_and_engine(action.symbol.clone(), &state_clone).await.subscribe();

                                        pin!(cancel_rx);

                                        loop {
                                            select!{
                                                _ = &mut cancel_rx => break, // unsubscribe triggered
                                                Ok(signal) = rx.recv() => {
                                                    if tx.send(signal).await.is_err() {
                                                        tracing::warn!("Main loop dropped, client disconnected");
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    });
                                },
                                Action::Unsubscribe => {
                                    if let Some(cancel_tx) = cancel_map.remove(&action.symbol) {
                                        let _ = cancel_tx.send(());
                                    }
                                }
                            }
                        },
                        Err(e) => tracing::warn!("Invalid message {}", e)
                    }
                   Message::Close(_) => break,
                    _ => {}
                }
            }
            Some(signal) = signal_rx.recv() => {
                let json = serde_json::to_string(&signal).unwrap_or_default();
                let response = socket.send(Message::Text(json.into())).await;

                match response {
                    Err(e) => {
                        tracing::error!("Socket error when sending => {}", e);
                        break;
                    }
                    _ => {}
                }
             }
        }
    }
}

async fn start_stream_and_engine(symbol: String, state: &AppState) -> Sender<SignalEvent> {
    let ws_url = state.binance_ws_url.clone();
    let pg_pool = state.pg_pool.clone();

    let mut map = state.broadcast_map.write().await;
    if let Some(existing) = map.get(&symbol) {
        return existing.clone();
    }

    let (sender, _) = broadcast::channel::<SignalEvent>(50);

    let sender_clone = sender.clone();
    map.insert(symbol.clone(), sender.clone());

    spawn(async move {
        match engine::stream::start_stream(symbol.clone(), ws_url).await {
            Ok(tick_rx) => {
                // Only fetch history if stream connected successfully
                let seed_prices = match engine::history::fetch_seed_prices(&symbol, 35).await {
                    Ok(prices) => prices,
                    Err(e) => {
                        tracing::warn!("Failed to fetch seed prices for {}: {}", symbol, e);
                        vec![] // fall back to empty — will just take longer to warm up
                    }
                };

                engine::signal::run_signal_engine(tick_rx, sender, pg_pool, seed_prices).await;
            }
            Err(e) => tracing::error!("Failed to start stream for {}: {}", symbol, e),
        };
    });

    sender_clone
}

pub async fn health() -> &'static str {
    "OK"
}
