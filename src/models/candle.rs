use crate::models::tick::Kline;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct Candle {
    pub o: f64,
    pub h: f64,
    pub l: f64,
    pub c: f64,
    pub v: f64,
    pub timestamp: i64,
}

impl From<&Kline> for Candle {
    fn from(k: &Kline) -> Self {
        Candle {
            timestamp: k.t,
            o: k.open(),
            h: k.high(),
            l: k.low(),
            c: k.close(),
            v: k.volume(),
        }
    }
}
