mod error;
mod house;

use std::sync::{Arc, Mutex};

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use shared::{Device, NewDevice, NewRoom, Report, Room};

pub use error::AppError;
pub use house::House;

type Db = Arc<Mutex<House>>;

// запуск сервера на уже открытом сокете (нужно main.rs и тестам)
pub async fn serve(listener: tokio::net::TcpListener) -> std::io::Result<()> {
    axum::serve(listener, app()).await
}

pub fn app() -> Router {
    let db: Db = Arc::new(Mutex::new(House::default()));

    Router::new()
        .route("/rooms", get(list_rooms).post(add_room))
        .route("/rooms/{room_id}", get(get_room).delete(delete_room))
        .route(
            "/rooms/{room_id}/devices",
            get(list_devices).post(add_device),
        )
        .route(
            "/rooms/{room_id}/devices/{device_id}",
            get(get_device).delete(delete_device),
        )
        .route("/report", get(report))
        .with_state(db)
}

// кривой JSON / неизвестный тип устройства -> 400 с нашим форматом ошибки
fn parse<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, AppError> {
    body.map(|Json(v)| v)
        .map_err(|e| AppError::BadRequest(e.body_text()))
}

async fn list_rooms(State(db): State<Db>) -> Json<Vec<Room>> {
    Json(db.lock().unwrap().rooms())
}

async fn add_room(
    State(db): State<Db>,
    body: Result<Json<NewRoom>, JsonRejection>,
) -> Result<(StatusCode, Json<Room>), AppError> {
    let new = parse(body)?;
    let room = db.lock().unwrap().add_room(&new.name)?;
    Ok((StatusCode::CREATED, Json(room)))
}

async fn get_room(State(db): State<Db>, Path(id): Path<u64>) -> Result<Json<Room>, AppError> {
    Ok(Json(db.lock().unwrap().room(id)?))
}

async fn delete_room(State(db): State<Db>, Path(id): Path<u64>) -> Result<StatusCode, AppError> {
    db.lock().unwrap().remove_room(id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_devices(
    State(db): State<Db>,
    Path(room_id): Path<u64>,
) -> Result<Json<Vec<Device>>, AppError> {
    Ok(Json(db.lock().unwrap().devices(room_id)?))
}

async fn add_device(
    State(db): State<Db>,
    Path(room_id): Path<u64>,
    body: Result<Json<NewDevice>, JsonRejection>,
) -> Result<(StatusCode, Json<Device>), AppError> {
    let new = parse(body)?;
    let device = db.lock().unwrap().add_device(room_id, new)?;
    Ok((StatusCode::CREATED, Json(device)))
}

async fn get_device(
    State(db): State<Db>,
    Path((room_id, id)): Path<(u64, u64)>,
) -> Result<Json<Device>, AppError> {
    Ok(Json(db.lock().unwrap().device(room_id, id)?))
}

async fn delete_device(
    State(db): State<Db>,
    Path((room_id, id)): Path<(u64, u64)>,
) -> Result<StatusCode, AppError> {
    db.lock().unwrap().remove_device(room_id, id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn report(State(db): State<Db>) -> Json<Report> {
    Json(db.lock().unwrap().report())
}
