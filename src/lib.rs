use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::{error, info};
mod service;
mod utils;
mod models;
use service::task_registry::*;
use utils::util::*;
use models::model_generator::*;

#[derive(Clone, Default)]
pub struct Service {
    pub task_registry: TaskRegistry,
    pub model_generator: MockQBModel,
}

pub async fn run() {
    info!("Service is running");
    let app = Router::new()
        .route("/api/v1/status", get(check_service))
        .route("/api/v1/create_model", post(create_model_handler))
        .with_state(Service::default());

    info!("Server strart listening on port 3000");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn check_service() -> (StatusCode, Json<Value>) {
    let response = serde_json::json!({
        "status": true,
        "message": "Service is running"
    });
    (StatusCode::OK, Json(response))
}

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    word_id: Option<usize>,
    callbackurl: Option<String>,
    body: Option<Vec<String>>,
}

async fn create_model_handler(Json(payload): Json<Message>) -> (StatusCode, Json<Value>) {
    info!("Received payload: {:?}", payload);
    
    match &payload.word_id {
        Some(word_id) => info!("word_id: {}", word_id),
        None => {
            info!("word_id is missing");
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "code": StatusCode::BAD_REQUEST.as_u16(),
                    "message": "缺少必填参数: word_id",
                })),
            );
        }
    }
    match &payload.callbackurl {
        Some(url) => info!("callbackurl: {}", url),
        None => {
            info!("callbackurl is missing");
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "code": StatusCode::BAD_REQUEST.as_u16(),
                    "message": "缺少必填参数: callbackurl",
                })),
            );
        }
    }
    match &payload.body {
        Some(body) => {
            if body.is_empty() {
                info!("body is empty");
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "code": StatusCode::BAD_REQUEST.as_u16(),
                        "message": "参数 body 不能为空",
                    })),
                );
            }
            info!("body length: {}", body.len())
        }
        None => {
            info!("body is missing");
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "code": StatusCode::BAD_REQUEST.as_u16(),
                    "message": "缺少必填参数: body",
                })),
            );
        }
    }

    let path_list = decode_base64_images(payload.body.as_ref().unwrap()).await;
    if let Err(err) = path_list {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "code": StatusCode::BAD_REQUEST.as_u16(),
                "message": err,
            })),
        );
    }

    let path_list = match path_list {
        Ok(ref paths) => paths,
        Err(e) => {
            error!("Failed to decode base64 images: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "code": StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                    "message": "保存base64图片失败",
                })),
            );
        }
    };

    (
        StatusCode::OK,
        Json(serde_json::json!({
            "code": StatusCode::OK.as_u16(),
            "message": "任务已接收，正在处理",
            "data": {
                "list": path_list.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>(),
                "word_id": payload.word_id,
                "status": "processing",
            }
        })),
    )
}
