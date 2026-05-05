use crate::{
    models::signal::{Signal, SignalRecord},
    routes::signals::SignalQuery,
};
use chrono;
use sqlx;

pub async fn save_signal(pool: &sqlx::PgPool, signal: &Signal) -> Result<(), anyhow::Error> {
    sqlx::query!(
        "INSERT INTO signals (symbol, signal_type, price, created_at, rsi, macd, macd_signal, bb_upper, bb_lower, candle_timestamp) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        signal.symbol,
        signal.signal_type.to_string(),
        signal.price,
        chrono::Utc::now(),
        signal.rsi,
        signal.macd,
        signal.macd_signal,
        signal.bb_upper,
        signal.bb_lower,
        signal.timestamp
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_signals(
    pool: &sqlx::PgPool,
    params: SignalQuery,
) -> Result<Vec<SignalRecord>, anyhow::Error> {
    let mut query_builder = sqlx::QueryBuilder::new("SELECT * FROM signals");

    if let Some(symbol) = params.symbol {
        query_builder.push(" WHERE symbol = ");
        query_builder.push_bind(symbol);
    }

    query_builder.push(" ORDER BY created_at DESC");

    let limit = if let Some(lim) = params.limit {
        lim
    } else {
        50i64
    };

    query_builder.push(" LIMIT ");
    query_builder.push_bind(limit);

    let signals = query_builder
        .build_query_as::<SignalRecord>()
        .fetch_all(pool)
        .await?;

    Ok(signals)
}
