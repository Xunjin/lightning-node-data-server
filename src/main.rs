use axum::{
    Json, Router, debug_handler,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use reqwest::Client;
use serde_json::Value;

const NODE_RANKING_URL: &str = "https://mempool.space/api/v1/lightning/nodes/rankings/connectivity";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();

    let app = Router::new()
        .route("/nodes", get(fetch_node_rankings))
        .with_state(client);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();

    Ok(())
}

// Added a debug handler for better error messages during development.
#[debug_handler]
async fn fetch_node_rankings(State(client): State<Client>) -> Result<Json<Value>, AppError> {
    let response = client.get(NODE_RANKING_URL).send().await?;
    let data = response.json::<Value>().await?;
    Ok(Json(data))
}


// Handles application errors using anyhow, to avoid boilerplate.
struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Something went wrong: {}", self.0),
        )
            .into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}
