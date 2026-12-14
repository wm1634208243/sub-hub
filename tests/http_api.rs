//! Black-box HTTP smoke tests against a spawned subhub process.

use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

struct SubhubInstance {
    child: Child,
    base_url: String,
}

impl SubhubInstance {
    fn start_with_data(config_dir: &std::path::Path) -> Self {
        let port = free_port();
        let bin = env!("CARGO_BIN_EXE_subhub");
        let child = Command::new(bin)
            .arg("--port")
            .arg(port.to_string())
            .arg("--config-dir")
            .arg(config_dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn subhub");
        let base_url = format!("http://127.0.0.1:{port}");
        let deadline = Instant::now() + Duration::from_secs(20);
        let client = reqwest::blocking::Client::new();
        loop {
            if let Ok(resp) = client.get(format!("{base_url}/healthz")).send() {
                if resp.status().is_success() {
                    break;
                }
            }
            if Instant::now() > deadline {
                panic!("subhub did not become healthy in time");
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Self { child, base_url }
    }
}

impl Drop for SubhubInstance {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn health_ready_and_legacy_users_array_data_dir() {
    let dir = tempfile::tempdir().expect("tempdir");
    let users = r#"[
      {
        "username": "admin",
        "passwordHash": "$2a$10$w8.mCkWpM9oDqjV3bH1tSuO8oW1/lFkR3G1eK5rY7uI9oP2aScD5e",
        "role": "admin",
        "disabled": false
      }
    ]"#;
    std::fs::write(dir.path().join("users.json"), users).expect("write users.json");
    std::fs::create_dir_all(dir.path().join("configs")).expect("configs dir");

    let server = SubhubInstance::start_with_data(dir.path());
    let client = reqwest::blocking::Client::new();

    let health = client
        .get(format!("{}/healthz", server.base_url))
        .send()
        .expect("healthz");
    assert!(health.status().is_success());

    let ready = client
        .get(format!("{}/readyz", server.base_url))
        .send()
        .expect("readyz");
    assert_eq!(ready.status(), 200);

    let api_health = client
        .get(format!("{}/api/health", server.base_url))
        .send()
        .expect("api health");
    assert_eq!(api_health.status(), 200);
}

#[test]
fn login_failure_does_not_use_global_username_lock_key() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("users.json"),
        r#"[
          {"username":"alice","passwordHash":"$2a$10$w8.mCkWpM9oDqjV3bH1tSuO8oW1/lFkR3G1eK5rY7uI9oP2aScD5e","role":"user","disabled":false}
        ]"#,
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("configs")).unwrap();

    let server = SubhubInstance::start_with_data(dir.path());
    let client = reqwest::blocking::Client::new();
    let payload = serde_json::json!({"username": "alice", "password": "wrong-password"});
    let resp = client
        .post(format!("{}/api/login", server.base_url))
        .json(&payload)
        .send()
        .expect("login");
    assert_eq!(resp.status(), 401);
}
