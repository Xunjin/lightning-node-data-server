use axum::{
    Json, Router, debug_handler,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use reqwest::Client;
use rust_decimal::{Decimal, dec};
use serde::{Deserialize, Serialize};
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

const NODE_RANKING_URL: &str = "https://mempool.space/api/v1/lightning/nodes/rankings/connectivity";

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                format!(
                    "{}=debug,tower_http=debug,axum::rejection=trace",
                    env!("CARGO_CRATE_NAME")
                )
                .into()
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let db_connection_str = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_connection_str)
        .await
        .expect("can't connect to database");

    let client = Client::new();

    let app = Router::new()
        .route("/nodes", get(fetch_node_rankings))
        .with_state(client);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

// Added a debug handler for better error messages during development.
#[debug_handler]
async fn fetch_node_rankings(
    State(client): State<Client>,
) -> Result<Json<Vec<NodeRanking>>, AppError> {
    let response = client.get(NODE_RANKING_URL).send().await?;
    let data = response.json::<Vec<NodeRanking>>().await?;

    println!("{:?}", data);

    let corrected_data = data
        .into_iter()
        .map(|node| NodeRanking {
            capacity: node.sats_to_btc(),
            ..node
        })
        .collect();

    Ok(Json(corrected_data))
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct NodeRanking {
    public_key: String,
    alias: String,
    capacity: Decimal,
    first_seen: u64,
}

// TODO: Write the test for 550.000 sats be 0,00550000 BTC
impl NodeRanking {
    pub fn sats_to_btc(&self) -> Decimal {
        let mut capacity = self.capacity / dec!(100_000_000);
        capacity.rescale(8);
        capacity
    }
}

// fn job_scheduler() {

//     loop {
//         select! {
//             _ =
//         }
//     }
// }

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
