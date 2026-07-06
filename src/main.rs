pub mod entity;

use futures::executor::block_on;
use sea_orm::{ConnectionTrait, Database, DatabaseConnection, DbErr, EntityTrait, Statement};
use axum::{
    Json, Router, http::StatusCode, routing::{get, post},
    extract::State,
    extract::Path
};
use serde_json::{Value, json};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
enum Think {
    Low,
    Medium,
    High
}

#[derive(Deserialize, Serialize)]
struct ResponsePayload {
    done: bool,
    response: String,
    total_duration: u32
}


#[derive(Deserialize, Serialize)]
struct RequestPayload {
    stream: bool,
    model: String,
    prompt: String,
    think: Think,
    system: String,
}

#[derive(Clone)]
struct AppState {
    db: DatabaseConnection
}

async fn init_db() -> Result<DatabaseConnection, DbErr> {
    let db = Database::connect("postgres://postgres:password@127.0.0.1").await?;
    db.execute(
        Statement::from_string(
            db.get_database_backend(), format!("CREATE DATABASE \"{}\";", "chat" ))).await?;
    Ok(db)
}

#[tokio::main]
async fn main() {

    let db = match block_on(init_db()) {
        Ok(db) => db,
        Err(err) => panic!("error {}", err)
    };

    let state = AppState {db};

    let app = Router::new()
        .route("/call/chat", post(call_chat))
        .route("/call/tool", get(call_tool))
        .route("/call/agent", get(call_agent))
        .route("/call/mini", get(call_mini))
        .with_state(state);
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server is online");
    axum::serve(listener, app).await.unwrap();
}

async fn version() -> &'static str { "This server is running on v0.0.1"}

async fn call_tool() {}

async fn call_chat(
    Path(session_id): Path<String>,
    State(state): State<AppState>, Json(payload): Json<RequestPayload>) -> Result<Json<ResponsePayload>, StatusCode>{
    let client = reqwest::Client::new();

    let sess: Option<session::Model>= session::Entity::find_by_id(session_id).one(&state.db).await.unwrap();

    let reqpayload = RequestPayload {
        stream: false,
        model: payload.model.clone(),
        prompt: payload.prompt.clone(),
        think: Think::Low,
        system: payload.system.clone()
    };

    let response = client
        .post("http://localhost:11434/api/generate")
        .json(&reqpayload)
        .send()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR )?;
    let body: ResponsePayload = response.json().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(body))
}

async fn call_agent() {
}

async fn call_mini() -> Json<Value>{
    Json(json!({"response":"MINI AI RESPONSE"}))
}
