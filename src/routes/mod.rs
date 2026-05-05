pub mod signals;

use axum::Router;
use tower_http::services::ServeDir;

use crate::state::AppState;

pub fn app_router(state: AppState) -> Router {
    Router::new()
        .merge(signals::router(state))
        .fallback_service(ServeDir::new("static"))
}
