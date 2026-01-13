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
use sqlx::query;
use tokio::select;
use std::time::Duration;
use time::OffsetDateTime;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

const NODE_RANKING_URL: &str = "https://mempool.space/api/v1/lightning/nodes/rankings/connectivity";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                format!(
                    "{}=debug,tower_http=debug,axum::rejection=trace",
                    //TODO: Need to improve the logging
                    env!("CARGO_CRATE_NAME")
                )
                .into()
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    dotenvy::dotenv()?;

    let db_connection_str = std::env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_connection_str)
        .await
        .expect("can't connect to database");

    let client = Client::new();

    //TODO: Move this in the job_scheduler function with tokio_select! way too many crates already lol
    let data = fetch_node_rankings_from_url(&client).await?;
    save_node_rankings_to_db(data, &pool).await?;

    let app = Router::new()
        .route("/nodes", get(fetch_node_rankings))
        .with_state(client);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await?;
    Ok(())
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

//TODO: Improve conversion between structs, could use custom serde to do it.
#[derive(Debug)]
struct NodeRankingDb {
    public_key: [u8; 33],
    alias: String,
    capacity: Decimal,
    first_seen: u64,
}

async fn fetch_node_rankings_from_url(client: &Client) -> anyhow::Result<Vec<NodeRanking>> {
    let response = client.get(NODE_RANKING_URL).send().await?;
    let node_rankings = response.json::<Vec<NodeRanking>>().await?;

    Ok(node_rankings)
}

async fn save_node_rankings_to_db(nodes: Vec<NodeRanking>, pool: &PgPool) -> anyhow::Result<()> {
    let mut public_keys = Vec::new();
    let mut aliases = Vec::new();
    let mut capacities = Vec::new();
    let mut first_seens = Vec::new();

    for node in nodes {
        //TODO: Should I really save this as hex data in the database? It can be really unreadable
        public_keys.push(hex::decode(&node.public_key)?);
        aliases.push(node.alias.clone());
        capacities.push(node.sats_to_btc());
        //TODO: Probably I could use serde to do it automagically?!
        first_seens.push(OffsetDateTime::from_unix_timestamp(node.first_seen as i64)?);
    }

    query!(
        r#"
        INSERT INTO public.node_rankings (public_key, alias, capacity, first_seen)
        SELECT * FROM UNNEST($1::BYTEA[], $2::TEXT[], $3::DECIMAL[], $4::TIMESTAMPTZ[])
        ON CONFLICT (public_key) DO UPDATE SET
        alias = EXCLUDED.alias,
        capacity = EXCLUDED.capacity,
        first_seen = EXCLUDED.first_seen
        "#,
        &public_keys,
        &aliases,
        &capacities,
        &first_seens
    )
    .execute(pool)
    .await?;

    Ok(())
}

// fn job_scheduler(client: &Client) {

//     loop {
//         select! {
//             _ =
//         }
//     }
// }

// Handles application errors using anyhow, to avoid boilerplate.
// TODO: This is a wierd mix of anyhow and core::Result, probably need to move to a new module.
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
