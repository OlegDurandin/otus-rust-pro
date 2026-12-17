// в релизе на Windows не нужно лишнее консольное окно
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;

use std::env;

use api::Api;
use shared::{Device, DeviceKind, DeviceStatus, NewDevice, NewRoom, Report, Room};
use tauri::State;

const DEFAULT_API: &str = "http://127.0.0.1:3000";

#[tauri::command]
fn backend_url(api: State<'_, Api>) -> String {
    api.base().to_string()
}

#[tauri::command]
async fn list_rooms(api: State<'_, Api>) -> Result<Vec<Room>, String> {
    api.get("/rooms").await
}

#[tauri::command]
async fn get_room(api: State<'_, Api>, room_id: u64) -> Result<Room, String> {
    api.get(&format!("/rooms/{}", room_id)).await
}

#[tauri::command]
async fn add_room(api: State<'_, Api>, name: String) -> Result<Room, String> {
    api.post("/rooms", &NewRoom { name }).await
}

#[tauri::command]
async fn delete_room(api: State<'_, Api>, room_id: u64) -> Result<(), String> {
    api.delete(&format!("/rooms/{}", room_id)).await
}

#[tauri::command]
async fn list_devices(api: State<'_, Api>, room_id: u64) -> Result<Vec<Device>, String> {
    api.get(&format!("/rooms/{}/devices", room_id)).await
}

#[tauri::command]
async fn get_device(api: State<'_, Api>, room_id: u64, device_id: u64) -> Result<Device, String> {
    api.get(&format!("/rooms/{}/devices/{}", room_id, device_id))
        .await
}

#[tauri::command]
async fn add_device(
    api: State<'_, Api>,
    room_id: u64,
    name: String,
    kind: DeviceKind,
    status: DeviceStatus,
) -> Result<Device, String> {
    let body = NewDevice { name, kind, status };
    api.post(&format!("/rooms/{}/devices", room_id), &body)
        .await
}

#[tauri::command]
async fn delete_device(api: State<'_, Api>, room_id: u64, device_id: u64) -> Result<(), String> {
    api.delete(&format!("/rooms/{}/devices/{}", room_id, device_id))
        .await
}

#[tauri::command]
async fn get_report(api: State<'_, Api>) -> Result<Report, String> {
    api.get("/report").await
}

fn main() {
    let base = env::var("SMART_HOME_API").unwrap_or_else(|_| DEFAULT_API.to_string());

    tauri::Builder::default()
        .manage(Api::new(&base))
        .invoke_handler(tauri::generate_handler![
            backend_url,
            list_rooms,
            get_room,
            add_room,
            delete_room,
            list_devices,
            get_device,
            add_device,
            delete_device,
            get_report,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
