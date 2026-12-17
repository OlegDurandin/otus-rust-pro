// Интеграционные тесты: поднимаем backend на свободном порту и ходим в него по HTTP.

use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use shared::{ApiError, Device, DeviceKind, DeviceStatus, Report, Room};

struct TestApp {
    url: String,
    client: Client,
}

impl TestApp {
    async fn start() -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, backend::app()).await.unwrap();
        });
        TestApp {
            url: format!("http://{}", addr),
            client: Client::new(),
        }
    }

    async fn get(&self, path: &str) -> reqwest::Response {
        self.client
            .get(format!("{}{}", self.url, path))
            .send()
            .await
            .unwrap()
    }

    async fn post(&self, path: &str, body: Value) -> reqwest::Response {
        self.client
            .post(format!("{}{}", self.url, path))
            .json(&body)
            .send()
            .await
            .unwrap()
    }

    async fn delete(&self, path: &str) -> reqwest::Response {
        self.client
            .delete(format!("{}{}", self.url, path))
            .send()
            .await
            .unwrap()
    }

    async fn add_room(&self, name: &str) -> Room {
        let resp = self.post("/rooms", json!({ "name": name })).await;
        assert_eq!(resp.status(), StatusCode::CREATED);
        resp.json().await.unwrap()
    }

    async fn add_device(&self, room_id: u64, name: &str, kind: &str, status: &str) -> Device {
        let resp = self
            .post(
                &format!("/rooms/{}/devices", room_id),
                json!({ "name": name, "kind": kind, "status": status }),
            )
            .await;
        assert_eq!(resp.status(), StatusCode::CREATED);
        resp.json().await.unwrap()
    }
}

async fn error_text(resp: reqwest::Response) -> String {
    resp.json::<ApiError>().await.unwrap().error
}

#[tokio::test]
async fn create_and_get_room() {
    let app = TestApp::start().await;
    let room = app.add_room("kitchen").await;
    assert_eq!(room.name, "kitchen");
    assert_eq!(room.devices, 0);

    let resp = app.get(&format!("/rooms/{}", room.id)).await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(resp.json::<Room>().await.unwrap(), room);
}

#[tokio::test]
async fn list_rooms() {
    let app = TestApp::start().await;
    assert!(
        app.get("/rooms")
            .await
            .json::<Vec<Room>>()
            .await
            .unwrap()
            .is_empty()
    );

    app.add_room("kitchen").await;
    app.add_room("bedroom").await;

    let rooms: Vec<Room> = app.get("/rooms").await.json().await.unwrap();
    let names: Vec<&str> = rooms.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["kitchen", "bedroom"]);
}

#[tokio::test]
async fn create_and_get_device() {
    let app = TestApp::start().await;
    let room = app.add_room("kitchen").await;
    let device = app.add_device(room.id, "kettle", "socket", "on").await;
    assert_eq!(device.name, "kettle");
    assert_eq!(device.kind, DeviceKind::Socket);
    assert_eq!(device.status, DeviceStatus::On);

    let resp = app
        .get(&format!("/rooms/{}/devices/{}", room.id, device.id))
        .await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(resp.json::<Device>().await.unwrap(), device);
}

#[tokio::test]
async fn device_status_is_off_by_default() {
    let app = TestApp::start().await;
    let room = app.add_room("kitchen").await;
    let resp = app
        .post(
            &format!("/rooms/{}/devices", room.id),
            json!({ "name": "t1", "kind": "thermometer" }),
        )
        .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    assert_eq!(
        resp.json::<Device>().await.unwrap().status,
        DeviceStatus::Off
    );
}

#[tokio::test]
async fn list_room_devices() {
    let app = TestApp::start().await;
    let kitchen = app.add_room("kitchen").await;
    let bedroom = app.add_room("bedroom").await;
    app.add_device(kitchen.id, "kettle", "socket", "on").await;
    app.add_device(kitchen.id, "t1", "thermometer", "on").await;
    app.add_device(bedroom.id, "lamp", "socket", "off").await;

    let devices: Vec<Device> = app
        .get(&format!("/rooms/{}/devices", kitchen.id))
        .await
        .json()
        .await
        .unwrap();
    let names: Vec<&str> = devices.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["kettle", "t1"]);

    let room: Room = app
        .get(&format!("/rooms/{}", kitchen.id))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(room.devices, 2);
}

#[tokio::test]
async fn delete_device() {
    let app = TestApp::start().await;
    let room = app.add_room("kitchen").await;
    let device = app.add_device(room.id, "kettle", "socket", "on").await;
    let path = format!("/rooms/{}/devices/{}", room.id, device.id);

    assert_eq!(app.delete(&path).await.status(), StatusCode::NO_CONTENT);
    assert_eq!(app.get(&path).await.status(), StatusCode::NOT_FOUND);
    assert_eq!(app.delete(&path).await.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_room() {
    let app = TestApp::start().await;
    let room = app.add_room("kitchen").await;
    app.add_device(room.id, "kettle", "socket", "on").await;
    let path = format!("/rooms/{}", room.id);

    assert_eq!(app.delete(&path).await.status(), StatusCode::NO_CONTENT);
    assert_eq!(app.get(&path).await.status(), StatusCode::NOT_FOUND);
    // вместе с комнатой пропадают и её устройства
    let resp = app.get(&format!("{}/devices", path)).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn house_report() {
    let app = TestApp::start().await;
    let kitchen = app.add_room("kitchen").await;
    let bedroom = app.add_room("bedroom").await;
    app.add_room("garage").await;
    app.add_device(kitchen.id, "kettle", "socket", "on").await;
    app.add_device(kitchen.id, "t1", "thermometer", "on").await;
    app.add_device(bedroom.id, "lamp", "socket", "off").await;

    let resp = app.get("/report").await;
    assert_eq!(resp.status(), StatusCode::OK);
    let report: Report = resp.json().await.unwrap();

    assert_eq!(report.rooms_count, 3);
    assert_eq!(report.devices_count, 3);
    assert_eq!(report.sockets, 2);
    assert_eq!(report.thermometers, 1);
    assert_eq!(report.on, 2);
    assert_eq!(report.off, 1);
    let per_room: Vec<(&str, usize)> = report
        .rooms
        .iter()
        .map(|r| (r.name.as_str(), r.devices))
        .collect();
    assert_eq!(per_room, [("kitchen", 2), ("bedroom", 1), ("garage", 0)]);
}

#[tokio::test]
async fn not_found_errors() {
    let app = TestApp::start().await;
    let resp = app.get("/rooms/42").await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    assert_eq!(error_text(resp).await, "room 42 not found");

    let room = app.add_room("kitchen").await;
    let resp = app.get(&format!("/rooms/{}/devices/42", room.id)).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        error_text(resp).await,
        format!("device 42 not found in room {}", room.id)
    );
}

#[tokio::test]
async fn add_device_to_missing_room() {
    let app = TestApp::start().await;
    let resp = app
        .post(
            "/rooms/42/devices",
            json!({ "name": "kettle", "kind": "socket" }),
        )
        .await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    assert_eq!(error_text(resp).await, "room 42 not found");
}

#[tokio::test]
async fn validation_errors() {
    let app = TestApp::start().await;

    let resp = app.post("/rooms", json!({ "name": "  " })).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    assert_eq!(error_text(resp).await, "name must not be empty");

    // нет поля name
    let resp = app.post("/rooms", json!({})).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    app.add_room("kitchen").await;
    let resp = app.post("/rooms", json!({ "name": "kitchen" })).await;
    assert_eq!(resp.status(), StatusCode::CONFLICT);

    let room = app.add_room("bedroom").await;
    let resp = app
        .post(
            &format!("/rooms/{}/devices", room.id),
            json!({ "name": "x", "kind": "toaster" }),
        )
        .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    assert!(error_text(resp).await.contains("unknown variant"));
}
