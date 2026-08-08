pub mod entity;


use crate::entity::{chat::{Model}, *};
use futures::{executor::block_on};
use sea_orm::{ActiveModelTrait,ColumnTrait, ActiveValue, ConnectionTrait, Database, DatabaseConnection, DbErr, EntityTrait, QueryFilter, Statement};
use axum::{
    Json, Router, extract::{Path, State}, http::StatusCode, response::{Result}, routing::{get, post}
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
enum Think {
    Low,
    Medium,
    High
}

impl From<Think> for String {
    fn from(think: Think) -> Self {
        match think {
            Think::Low => "low".to_string(),
            Think::Medium => "medium".to_string(),
            Think::High => "high".to_string()
        }
    }
}

#[derive(Deserialize, Serialize)]
struct OllamaResponsePayload {
    done: bool,
    response: String,
}

#[derive(Deserialize, Serialize)]
struct ConfirmationResponse {
    success: bool
}

#[derive(Deserialize, Serialize)]
struct SessionCreationResponse {
    id: String
}

#[derive(Deserialize, Serialize)]
struct ConversationResponses {
    session: String,
    conversations: Vec<Conversation>
}

#[derive(Deserialize, Serialize)]
struct Conversation {
    user: bool,
    msg: String
}


#[derive(Deserialize, Serialize)]
struct RequestPayload {
    prompt: String,
    think: Think,
    model: String
}

#[derive(Deserialize, Serialize)]
struct OllamaRequestPayload {
    stream: bool,
    model: String,
    prompt: String,
    // think: String,
    system: String,
}

#[derive(Clone)]
struct AppState {
    db: DatabaseConnection
}

async fn init_db() -> Result<DatabaseConnection, DbErr> {
    let db = Database::connect("postgres://myuser:mypassword@127.0.0.1").await?;

    let stmt = Statement::from_string(
        db.get_database_backend(),
        format!("CREATE DATABASE \"{}\";", "chat" ),
        );

    if let Err(err) = db.execute(stmt).await {
        if !err.to_string().contains("already exists") {
            return Err(err)
        }
    }

    Ok(db)
}

#[tokio::main]
async fn main() {

    let db = match block_on(init_db()) {
        Ok(db) => db,
        Err(err) => panic!("db initialization failed: {}", err)
    };

    let state = AppState {db};

    let app = Router::new()
        .route("/session/new", get(create_session))
        .route("/version", get(version))
        .route("/{session_id}/chat", get(fetch_conversation))
        .route("/{session_id}/update_chat", post(web_update_conversation))
        .route("/{session_id}/chat", post(ask_llm))
        .with_state(state);
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server is online");
    axum::serve(listener, app).await.unwrap();
}

async fn version() -> &'static str { "This server is running on v0.0.1"}

async fn create_session(State(state): State<AppState>) -> Result<Json<SessionCreationResponse>, StatusCode>{
    let session_id = uuid::Uuid::new_v4().to_string();
    let session = session::ActiveModel {
        id: ActiveValue::set(session_id)
    };
    let session: session::Model = session.insert(&state.db).await.unwrap();
    Ok(Json(SessionCreationResponse { id: session.id}))
}

async fn fetch_conversation(
    State(state): State<AppState>,
    Path(session_id): Path<String>
    ) -> Result<Json<ConversationResponses>, StatusCode>{
    // FIX: Probably Sort it out by entry timing
    let conversation = chat::Entity::find().filter(chat::Column::SessionId.eq(&session_id)).all(&state.db).await;
    match conversation {
       Ok(convo) => {
           if !convo.is_empty() {
               let convo: Vec<Conversation> = convo.into_iter().map(|x| Conversation { user: x.user, msg: x.text }).collect();
               Ok(Json(ConversationResponses { session: session_id, conversations: convo }))
           } else {
               Err(StatusCode::NOT_FOUND)
           }
       },
       Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

async fn update_conversation(state: AppState, session_id: String, payload: Conversation) -> Result<Model, DbErr> {
    let conversation = chat::ActiveModel {
        session_id: ActiveValue::Set(session_id),
        text: ActiveValue::Set(payload.msg),
        id: ActiveValue::NotSet,
        user: ActiveValue::Set(payload.user)
    };
    let conversation = conversation.insert(&state.db).await?;
    Ok(conversation)
}

async fn web_update_conversation(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Json(payload): Json<Conversation>
    ) -> Result<Json<ConfirmationResponse>, StatusCode> {
    let conversation = update_conversation(state, session_id, payload).await;
    match conversation {
        Ok(_) => Ok(Json(ConfirmationResponse{success: true})),
        Err(err) => {
            println!("{:?}", err);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn ask_llm(
    Path(session_id): Path<String>,
    State(state): State<AppState>,
    Json(payload): Json<RequestPayload>
    ) -> Result<Json<OllamaResponsePayload>, StatusCode> {

    // This would do the validation for session
    update_conversation(state.clone(), session_id.clone(), Conversation { user: true, msg: payload.prompt.clone() }).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let req =  OllamaRequestPayload {
        model: payload.model,
        // think: payload.think.into(),
        prompt: payload.prompt,
        stream: false,
        system: String::from("you are smart ai good in research")
    };

    let client = reqwest::Client::new();
    let response = client.post("http://localhost:11434/api/generate")
        .json(&req).send().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let response = response.json::<OllamaResponsePayload>(
        ).await.map_err(|e| {println!("{:#?}", e);StatusCode::INTERNAL_SERVER_ERROR})?;


    update_conversation(state.clone(), session_id.clone(), 
        Conversation { user: false, msg: response.response.clone() }
        ).await.map_err(|e| {println!("{:#?}", e);StatusCode::INTERNAL_SERVER_ERROR})?;
    Ok(Json(response))
}

