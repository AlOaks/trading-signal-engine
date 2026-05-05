use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct Signal {
    pub id: Option<i32>,
    pub symbol: String,
    pub signal_type: SignalType,
    pub price: f64,
    pub timestamp: i64,
    pub rsi: Option<f64>,
    pub macd: Option<f64>,
    pub macd_signal: Option<f64>,
    pub bb_upper: Option<f64>,
    pub bb_lower: Option<f64>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Clone, Deserialize, sqlx::FromRow)]
pub struct SignalRecord {
    pub id: i32,
    pub symbol: String,
    pub signal_type: String,
    pub price: f64,
    pub candle_timestamp: i64,
    pub rsi: Option<f64>,
    pub macd: Option<f64>,
    pub macd_signal: Option<f64>,
    pub bb_upper: Option<f64>,
    pub bb_lower: Option<f64>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct SignalEvent {
    pub symbol: String,
    pub signal_type: String,
    pub price: f64,
    pub timestamp: i64,
    pub rsi: Option<f64>,
    pub macd: Option<f64>,
    pub macd_signal: Option<f64>,
    pub bb_upper: Option<f64>,
    pub bb_lower: Option<f64>,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct WSAction {
    pub action: Action,
    pub symbol: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Action {
    Subscribe,
    Unsubscribe,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Subscribe => write!(f, "subscribe"),
            Action::Unsubscribe => write!(f, "unsubscribe"),
        }
    }
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub enum SignalType {
    Buy,
    Sell,
    Hold,
}

impl fmt::Display for SignalType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignalType::Buy => write!(f, "Buy"),
            SignalType::Sell => write!(f, "Sell"),
            SignalType::Hold => write!(f, "Hold"),
        }
    }
}
