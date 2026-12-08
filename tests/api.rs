use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use rust_lambda_template::Item;

fn app() -> axum::Router {
    rust_lambda_template::routes::app(rust_lambda_template::state::AppState::new())
}

fn app_with(state: rust_lambda_template::state::AppState) -> axum::Router {
    rust_lambda_template::routes::app(state)
}

#[tokio::test]
async fn health_returns_ok() {
    let resp = app()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
}

#[tokio::test]
async fn echo_mirrors_body() {
    let resp = app()
        .oneshot(Request::post("/echo").body(Body::from("hello lambda")).unwrap())
        .await
        .unwrap();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"hello lambda");
}

#[tokio::test]
async fn crud_lifecycle() {
    let state = rust_lambda_template::state::AppState::new();

    // create
    let payload = serde_json::json!({ "name": "widget" });
    let resp = app_with(state.clone())
        .oneshot(
            Request::post("/items")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let created: Item =
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(created.name, "widget");

    // get it back
    let resp = app_with(state.clone())
        .oneshot(
            Request::get(&format!("/items/{}", created.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // list should have 1
    let resp = app_with(state.clone())
        .oneshot(Request::get("/items").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let items: Vec<Item> =
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(items.len(), 1);

    // delete
    let resp = app_with(state.clone())
        .oneshot(
            Request::delete(&format!("/items/{}", created.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    // list should be empty now
    let items: Vec<Item> = serde_json::from_slice(
        &app_with(state)
            .oneshot(Request::get("/items").body(Body::empty()).unwrap())
            .await
            .unwrap()
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes(),
    )
    .unwrap();
    assert!(items.is_empty());
}

#[tokio::test]
async fn missing_item_404() {
    let resp = app()
        .oneshot(Request::get("/items/nope").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn blank_name_rejected() {
    let resp = app()
        .oneshot(
            Request::post("/items")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"name":"  "}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
