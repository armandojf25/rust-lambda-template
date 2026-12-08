use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;
use uuid::Uuid;

use crate::error::AppError;
use crate::state::AppState;
use crate::{CreateItem, Item};

pub async fn health() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

pub async fn echo(body: String) -> String {
    body
}

pub async fn list_items(State(state): State<AppState>) -> Json<Vec<Item>> {
    Json(state.items.read().await.clone())
}

pub async fn create_item(
    State(state): State<AppState>,
    Json(payload): Json<CreateItem>,
) -> Result<(StatusCode, Json<Item>), AppError> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::BadRequest("name cannot be blank".into()));
    }

    let item = Item {
        id: Uuid::new_v4().to_string(),
        name,
    };
    state.items.write().await.push(item.clone());

    Ok((StatusCode::CREATED, Json(item)))
}

pub async fn get_item(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<Item>, AppError> {
    let items = state.items.read().await;
    items
        .iter()
        .find(|i| i.id == id)
        .cloned()
        .map(Json)
        .ok_or_else(|| AppError::NotFound(format!("no item with id {id}")))
}

pub async fn delete_item(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<StatusCode, AppError> {
    let mut items = state.items.write().await;
    let before = items.len();
    items.retain(|i| i.id != id);
    if items.len() == before {
        return Err(AppError::NotFound(format!("no item with id {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}
