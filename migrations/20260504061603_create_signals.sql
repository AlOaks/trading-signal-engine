-- Add migration script here
-- Add migration script here
CREATE TABLE signals (
    -- SERIAL = auto-incrementing integer, Postgres generates this automatically
    -- PRIMARY KEY = unique identifier for each row, cannot be null
    id SERIAL PRIMARY KEY,

    -- VARCHAR(20) = variable length string, max 20 characters
    -- NOT NULL = this field is required, cannot be empty
    symbol VARCHAR(20) NOT NULL,

    -- stores "Buy", "Sell", or "Hold"
    signal_type VARCHAR(10) NOT NULL,

    -- DOUBLE PRECISION = 64-bit floating point number (same as f64 in Rust)
    price DOUBLE PRECISION NOT NULL,

    -- indicator values are nullable — we may not always have all three
    -- if there weren't enough candles yet to calculate, we store NULL
    rsi DOUBLE PRECISION,
    macd DOUBLE PRECISION,
    macd_signal DOUBLE PRECISION,
    bb_upper DOUBLE PRECISION,
    bb_lower DOUBLE PRECISION,

    -- TIMESTAMPTZ = timestamp with timezone, always stored in UTC
    -- DEFAULT NOW() = if you don't provide a value, Postgres fills it automatically
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    candle_timestamp BIGINT NOT NULL
);