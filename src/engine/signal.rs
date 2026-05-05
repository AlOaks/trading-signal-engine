use crate::indicators::{bollinger::BollingerBands, macd::Macd, rsi::Rsi};
use crate::models::signal::SignalEvent;
use crate::{
    db::postgres,
    models::{
        candle::Candle,
        signal::{Signal, SignalType},
        tick::Tick,
    },
};
use tokio::sync::{broadcast, mpsc};

pub async fn run_signal_engine(
    mut rx: mpsc::Receiver<Tick>,
    signal_sender: broadcast::Sender<SignalEvent>,
    pgdb: sqlx::PgPool,
    seed_prices: Vec<f64>,
) {
    // Init indicators
    let rsi = Rsi::new(None);
    let macd = Macd::new(None, None, None);
    let bb = BollingerBands::new(None, None);

    // Price history - we need at least 34 candles before indicators are meaningful
    let mut prices: Vec<f64> = seed_prices;

    // Listen for ticks from the stream
    while let Some(tick) = rx.recv().await {
        let candle = Candle::from(&tick.k);
        prices.push(candle.c);

        // Keep history bounded - 200 candles is plenty for all indicators.
        if prices.len() > 200 {
            prices.remove(0);
        }

        // Calculate indicators
        let rsi_val = rsi.calculate(&prices);
        let macd_val = macd.calculate(&prices);
        let bb_val = bb.calculate(&prices);

        let signal_type = evaluate(&rsi_val, &macd_val, &bb_val, candle.c);

        let signal = Signal {
            id: None,
            created_at: None,
            symbol: tick.s.clone(),
            signal_type: signal_type.clone(),
            price: candle.c,
            timestamp: candle.timestamp,
            rsi: rsi_val,
            macd: macd_val.map(|(m, _, _)| m),
            macd_signal: macd_val.map(|(_, s, _)| s),
            bb_upper: bb_val.map(|(u, _, _)| u),
            bb_lower: bb_val.map(|(_, _, l)| l),
        };

        let _ = postgres::save_signal(&pgdb, &signal).await;

        tracing::info!(
            "Signal: {:?} {} @ {}",
            signal.signal_type,
            signal.symbol,
            signal.price
        );

        let signal_event = SignalEvent {
            symbol: tick.s.clone(),
            signal_type: signal_type.to_string(),
            price: candle.c,
            timestamp: candle.timestamp,
            rsi: rsi_val,
            macd: macd_val.map(|(m, _, _)| m),
            macd_signal: macd_val.map(|(_, s, _)| s),
            bb_upper: bb_val.map(|(u, _, _)| u),
            bb_lower: bb_val.map(|(_, _, l)| l),
        };

        if signal_sender.send(signal_event).is_err() {
            break;
        }
    }
}

fn evaluate(
    rsi: &Option<f64>,
    macd: &Option<(f64, f64, f64)>,
    bb: &Option<(f64, f64, f64)>,
    price: f64,
) -> SignalType {
    let rsi_val = match rsi {
        Some(v) => *v,
        None => return SignalType::Hold,
    };

    let (macd_line, signal_line, _) = match macd {
        Some(v) => *v,
        None => return SignalType::Hold,
    };

    let (bb_upper, _, bb_lower) = match bb {
        Some(v) => *v,
        None => return SignalType::Hold,
    };

    // BUY: RSI oversold + MACD bullish crossover + price near lower band
    if rsi_val < 30.0 && macd_line > signal_line && price <= bb_lower * 1.01 {
        return SignalType::Buy;
    }

    // SELL: RSI overbought + MACD bearish crossover + price near upper band
    if rsi_val > 70.0 && macd_line < signal_line && price >= bb_upper * 0.99 {
        return SignalType::Sell;
    }

    SignalType::Hold
}
