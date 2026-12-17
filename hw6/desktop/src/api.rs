// HTTP-клиент к backend. Все ошибки превращаем в строку - её покажет UI.

use std::time::Duration;

use reqwest::{Client, RequestBuilder, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use shared::ApiError;

pub struct Api {
    client: Client,
    base: String,
}

impl Api {
    pub fn new(base: &str) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("can't create http client");
        Api {
            client,
            base: base.trim_end_matches('/').to_string(),
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let resp = self.send(self.client.get(self.url(path))).await?;
        read_json(resp).await
    }

    pub async fn post<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, String> {
        let resp = self
            .send(self.client.post(self.url(path)).json(body))
            .await?;
        read_json(resp).await
    }

    pub async fn delete(&self, path: &str) -> Result<(), String> {
        self.send(self.client.delete(self.url(path))).await?;
        Ok(())
    }

    async fn send(&self, req: RequestBuilder) -> Result<Response, String> {
        let resp = req.send().await.map_err(|e| {
            if e.is_connect() || e.is_timeout() {
                format!("backend is unavailable at {}", self.base)
            } else {
                format!("request failed: {}", e)
            }
        })?;

        if resp.status().is_success() {
            return Ok(resp);
        }
        // backend присылает {"error": "..."}, но на всякий случай есть запасной вариант
        let status = resp.status();
        let msg = match resp.json::<ApiError>().await {
            Ok(e) => e.error,
            Err(_) => status.canonical_reason().unwrap_or("error").to_string(),
        };
        Err(format!("{}: {}", status.as_u16(), msg))
    }
}

async fn read_json<T: DeserializeOwned>(resp: Response) -> Result<T, String> {
    resp.json()
        .await
        .map_err(|e| format!("bad response from backend: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::{Device, DeviceKind, DeviceStatus, NewDevice, NewRoom, Report, Room};

    async fn start_backend() -> Api {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(backend::serve(listener));
        // слэш в конце специально: Api должен его отрезать
        Api::new(&format!("http://{}/", addr))
    }

    #[tokio::test]
    async fn works_with_backend() {
        let api = start_backend().await;
        let room: Room = api
            .post(
                "/rooms",
                &NewRoom {
                    name: "kitchen".into(),
                },
            )
            .await
            .unwrap();
        let device: Device = api
            .post(
                &format!("/rooms/{}/devices", room.id),
                &NewDevice {
                    name: "kettle".into(),
                    kind: DeviceKind::Socket,
                    status: DeviceStatus::On,
                },
            )
            .await
            .unwrap();
        let report: Report = api.get("/report").await.unwrap();
        assert_eq!(report.devices_count, 1);

        api.delete(&format!("/rooms/{}/devices/{}", room.id, device.id))
            .await
            .unwrap();
        let devices: Vec<Device> = api
            .get(&format!("/rooms/{}/devices", room.id))
            .await
            .unwrap();
        assert!(devices.is_empty());
    }

    #[tokio::test]
    async fn backend_error_message() {
        let api = start_backend().await;
        let err = api.get::<Room>("/rooms/5").await.unwrap_err();
        assert_eq!(err, "404: room 5 not found");
    }

    #[tokio::test]
    async fn backend_unavailable() {
        // свободный порт, на котором никто не слушает
        let addr = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let api = Api::new(&format!("http://{}", addr));
        let err = api.get::<Vec<Room>>("/rooms").await.unwrap_err();
        assert!(err.starts_with("backend is unavailable"), "{}", err);
    }
}
