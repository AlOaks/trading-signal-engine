mod config;
mod db;
mod engine;
mod indicators;
mod models;
mod routes;
mod state;

use crate::models::signal::SignalEvent;
use axum::serve;
use std::{collections::HashMap, sync::Arc};
use tokio::{
    net::TcpListener,
    signal::ctrl_c,
    spawn,
    sync::{RwLock, broadcast},
};

use crate::{db::start_db_connections, state::AppState};

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // Get envs
    dotenvy::dotenv().ok();
    // init logs tracer
    tracing_subscriber::fmt::init();

    let config = config::Config::from_env()?;

    let pg_pool = start_db_connections(&config).await?;

    tracing::info!("Starting signal broadcast channel");

    let state = AppState {
        broadcast_map: Arc::new(RwLock::new(
            HashMap::<String, broadcast::Sender<SignalEvent>>::new(),
        )),

        binance_ws_url: config.binance_ws_url.clone(),
        pg_pool,
    };

    let app = routes::app_router(state);
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    spawn(async move { serve(listener, app).await.unwrap() });

    ctrl_c().await?;
    tracing::info!("Shutting down");
    Ok(())
}
