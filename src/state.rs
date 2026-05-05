use sqlx::PgPool;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{
    RwLock,
    broadcast::{self},
};

use crate::models::signal::SignalEvent;

#[derive(Clone)]
pub struct AppState {
    pub broadcast_map: Arc<RwLock<HashMap<String, broadcast::Sender<SignalEvent>>>>,
    pub pg_pool: PgPool,
    pub binance_ws_url: String,
}
