use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct Tick {
    pub e: String,
    pub s: String,
    pub k: Kline,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct Kline {
    pub t: i64,
    pub o: String,
    pub h: String,
    pub l: String,
    pub c: String,
    pub v: String,
    pub x: bool,
}

impl Kline {
    pub fn open(&self) -> f64 {
        self.o.parse().unwrap_or(0.0)
    }

    pub fn close(&self) -> f64 {
        self.c.parse().unwrap_or(0.0)
    }

    pub fn high(&self) -> f64 {
        self.h.parse().unwrap_or(0.0)
    }

    pub fn low(&self) -> f64 {
        self.l.parse().unwrap_or(0.0)
    }

    pub fn volume(&self) -> f64 {
        self.v.parse().unwrap_or(0.0)
    }
}
