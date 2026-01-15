use anyhow::{Context, Error, Result};
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use reqwest::Client;
use rust_decimal::{Decimal, dec};
use serde::{Deserialize, Serialize};
use sqlx::{
    postgres::{PgPool, PgPoolOptions},
    query, query_as,
};
use std::time::Duration;
use time::{OffsetDateTime, serde::rfc3339, serde::timestamp};
use tokio::{select, time::interval};
use tokio_util::sync::CancellationToken;
use tower_http::trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer};
use tracing::Level;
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
    tracing::info!("Starting lighting-node-data-server");

    let _ = dotenvy::dotenv();

    let db_connection_str =
        std::env::var("DATABASE_URL").expect("unable to find the DATABASE_URL env var");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_connection_str)
        .await
        .expect("Unable to connect to the database");

    let client = Client::new();
    let cancel_token = CancellationToken::new();

    let job_cancelation_token = cancel_token.clone();
    let job_pool = pool.clone();
    let job_client = client.clone();

    tokio::spawn(async move {
        job_scheduler(job_client, job_pool, job_cancelation_token).await;
    });

    let app = Router::new()
        .route("/nodes", get(get_node_rankings))
        .with_state(pool.clone())
        .fallback(handler_404)
        .layer(
            TraceLayer::new_for_http()
                .on_request(DefaultOnRequest::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .context("Unable to bind at the port 3000")
        .unwrap();

    tracing::info!("listening on {}", listener.local_addr().unwrap());
    let _ = axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::signal::ctrl_c()
                .await
                .expect("Unable to signal interrupt");
            cancel_token.cancel();
        })
        .await;
}

async fn get_node_rankings(State(pool): State<PgPool>) -> Result<Json<Vec<NodeRanking>>, AppError> {
    let nodes = query_as!(
        NodeRanking,
        r#"
        SELECT public_key, alias, capacity, first_seen FROM node_rankings
        "#
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(nodes))
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct NodeRanking {
    public_key: String,
    alias: String,
    capacity: Decimal,
    #[serde(serialize_with = "rfc3339::serialize")]
    #[serde(deserialize_with = "timestamp::deserialize")]
    first_seen: OffsetDateTime,
}

impl NodeRanking {
    pub fn sats_to_btc(&self) -> Decimal {
        let mut capacity = self.capacity / dec!(100_000_000);
        capacity.rescale(8);
        capacity
    }
}

async fn handler_404() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "Not found")
}

async fn fetch_node_rankings_from_url(client: &Client) -> Result<Vec<NodeRanking>> {
    let response = client.get(NODE_RANKING_URL).send().await?;
    let node_rankings = response.json::<Vec<NodeRanking>>().await?;

    Ok(node_rankings)
}

async fn save_node_rankings_to_db(nodes: Vec<NodeRanking>, pool: &PgPool) -> Result<()> {
    let mut public_keys = Vec::new();
    let mut aliases = Vec::new();
    let mut capacities = Vec::new();
    let mut first_seens = Vec::new();

    for node in nodes {
        public_keys.push(node.public_key.clone());
        aliases.push(node.alias.clone());
        capacities.push(node.sats_to_btc());
        first_seens.push(node.first_seen);
    }

    query!(
        r#"
        INSERT INTO public.node_rankings (public_key, alias, capacity, first_seen)
        SELECT * FROM UNNEST($1::VARCHAR[], $2::TEXT[], $3::DECIMAL[], $4::TIMESTAMPTZ[])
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

async fn job_scheduler(client: Client, pool: PgPool, cancel_token: CancellationToken) {
    let mut timer = interval(Duration::from_secs(10));

    loop {
        select! {
            _ = cancel_token.cancelled() => {
                tracing::info!("Graceful shutdown triggered");
                break;
            }
            _ = timer.tick() => {
                tracing::info!("Running lightning node background job...");

                if let Err(error) = async {
                    let nodes = fetch_node_rankings_from_url(&client).await?;
                    save_node_rankings_to_db(nodes, &pool).await?;

                   Ok::<(), Error>(())
                }.await {
                    tracing::error!("Failed to run node background job: {}", error);
                }
            }
        }
    }
}

struct AppError(Error);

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
    E: Into<Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

#[test]
fn test_stats_to_btc() {
    let node = NodeRanking {
        public_key: "test_key".into(),
        alias: "test_node".into(),
        capacity: dec!(550_000),
        first_seen: OffsetDateTime::now_utc(),
    };

    let btc = node.sats_to_btc();

    assert_eq!(btc, dec!(0.00550000));
    assert_eq!(btc.scale(), 8);
}

#[test]
fn test_first_sene_deserialization() {
    let json = r#"{
        "publicKey": "writing_json_by_awesome_hands",
        "alias": "NicePublicKeyCorrectFormatAbove",
        "capacity": 1202301,
        "firstSeen": 1768397868
        }"#;
    let de_data = serde_json::from_str::<NodeRanking>(json).unwrap();

    assert_eq!(de_data.first_seen.year(), 2026);
    assert_eq!(de_data.first_seen.month(), time::Month::January);
    assert_eq!(de_data.first_seen.day(), 14);
    assert_eq!(de_data.first_seen.hour(), 13);
    assert_eq!(de_data.first_seen.minute(), 37);
    assert_eq!(de_data.first_seen.second(), 48);
}

#[test]
fn test_first_sene_serialization() {
    use time::{Date, Month, Time, UtcOffset};
    let datetime = OffsetDateTime::new_in_offset(
        Date::from_calendar_date(2026, Month::January, 14).unwrap(),
        Time::from_hms(13, 37, 48).unwrap(),
        UtcOffset::from_hms(0, 0, 0).unwrap(),
    );

    let node = NodeRanking {
        public_key: "SomeNicePublicKey".into(),
        alias: "MyNameIsNotImportant".into(),
        capacity: dec!(100_000_000),
        first_seen: datetime,
    };

    let se_data = serde_json::to_string(&node).unwrap();

    assert!(se_data.contains(r#""firstSeen":"2026-01-14T13:37:48Z""#))
}
