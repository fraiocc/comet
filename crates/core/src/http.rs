use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use reqwest::Client;

pub fn build_client(timeout_secs: u64) -> Client {
    static CLIENTS: OnceLock<Mutex<HashMap<u64, Client>>> = OnceLock::new();
    let map = CLIENTS.get_or_init(|| Mutex::new(HashMap::new()));

    if let Ok(guard) = map.lock()
        && let Some(existing) = guard.get(&timeout_secs)
    {
        return existing.clone();
    }

    let client = Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(timeout_secs))
        .pool_idle_timeout(Duration::from_secs(90))
        .build()
        .unwrap_or_else(|_| Client::new());

    if let Ok(mut guard) = map.lock() {
        guard.insert(timeout_secs, client.clone());
    }

    client
}
