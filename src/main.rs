mod models;
mod store;
mod handlers;

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let store = store::create_store();

    let app = Router::new()
        .route("/", get(handlers::index))
        .route("/todos", post(handlers::create_todo))
        .route("/todos/:id/toggle", post(handlers::toggle_todo))
        .route("/todos/:id/delete", post(handlers::delete_todo_handler))
        .layer(TraceLayer::new_for_http())
        .with_state(store);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    
    println!("Server runs on http://127.0.0.1:3000");
    
    axum::serve(listener, app).await.unwrap();
} 