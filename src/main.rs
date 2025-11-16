mod state;
mod model;
mod controller;

use axum::{Router, routing::post};
use sqlx::PgPool;
use state::AppState;
use controller::add_client;

use dotenv::dotenv;
use std::env;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let db_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env");

    let pool = PgPool::connect(&db_url)
        .await
        .expect("Failed to connect to DB");

    let state = AppState { pool };

    let app = Router::new()
        .route("/client", post(add_client))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .unwrap();

    println!("Server running on http://localhost:8080");
    axum::serve(listener, app).await.unwrap();
}
