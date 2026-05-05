use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct BollingerBands {
    pub period: usize,
    pub multiplier: f64,
}

impl BollingerBands {
    pub fn new(period: Option<usize>, multiplier: Option<f64>) -> BollingerBands {
        BollingerBands {
            period: period.unwrap_or(20),
            multiplier: multiplier.unwrap_or(2.0),
        }
    }

    pub fn calculate(&self, prices: &[f64]) -> Option<(f64, f64, f64)> {
        let std_dev = std_deviation(prices);
        let sma = simple_moving_avg(prices);

        let upper = sma + (std_dev * 2.0);
        let lower = sma - (std_dev * 2.0);

        Some((upper, sma, lower))
    }
}

fn simple_moving_avg(prices: &[f64]) -> f64 {
    prices.iter().sum::<f64>() / prices.len() as f64
}

fn std_deviation(prices: &[f64]) -> f64 {
    let mean = simple_moving_avg(prices);

    let sqrd_diffs_avg =
        prices.iter().map(|p| (p - mean).powi(2)).sum::<f64>() / prices.len() as f64;

    sqrd_diffs_avg.sqrt()
}
