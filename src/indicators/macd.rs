use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct Macd {
    pub fast: usize,
    pub slow: usize,
    pub signal: usize,
}

impl Macd {
    pub fn new(fast: Option<usize>, slow: Option<usize>, signal: Option<usize>) -> Macd {
        Macd {
            fast: fast.unwrap_or(12),
            slow: slow.unwrap_or(26),
            signal: signal.unwrap_or(9),
        }
    }

    pub fn calculate(&self, prices: &[f64]) -> Option<(f64, f64, f64)> {
        if prices.len() < self.slow + self.signal - 1 {
            return None;
        }

        let macd_values: Vec<f64> = prices
            .windows(self.slow)
            .filter_map(|w| {
                let fast = ema(w, self.fast)?;
                let slow = ema(w, self.slow)?;
                Some(fast - slow)
            })
            .collect();

        let signal_line = ema(&macd_values, self.signal)?;

        let macd_line = *macd_values.last()?;

        let histogram = macd_line - signal_line;

        Some((macd_line, signal_line, histogram))
    }
}

fn ema(prices: &[f64], period: usize) -> Option<f64> {
    if prices.len() < period {
        return None;
    }

    let multiplier = 2.0 / (period as f64 + 1.0);

    let mut ema = prices[0];

    for price in &prices[1..] {
        let price_product = price * multiplier;
        let prev_ema_product = ema * (1.0 - multiplier);

        ema = price_product + prev_ema_product;
    }

    Some(ema)
}
