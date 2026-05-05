use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct Rsi {
    pub period: usize,
    pub closing_prices: Vec<f64>,
}

impl Rsi {
    pub fn new(period: Option<usize>) -> Rsi {
        Rsi {
            period: period.unwrap_or(14),
            closing_prices: Vec::new(),
        }
    }

    pub fn calculate(&self, prices: &[f64]) -> Option<f64> {
        if prices.len() < self.period {
            return None;
        }

        let mut losses = 0.0;
        let mut gains = 0.0;

        for w in prices.windows(2) {
            let change = w[1] - w[0];

            if change < 0.0 {
                losses += change.abs();
            } else {
                gains += change;
            }
        }

        let avg_losses = losses / self.period as f64;
        let avg_gains = gains / self.period as f64;

        if avg_losses == 0.0 {
            return Some(100.0);
        }

        let rs = avg_gains / avg_losses;

        Some(100.0 - (100.0 / (1.0 + rs)))
    }
}
