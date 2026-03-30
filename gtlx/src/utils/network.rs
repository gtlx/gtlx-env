use crate::utils::error::{DevEnvError, Result};
use std::time::Duration;

pub fn check_network(timeout_secs: u64) -> Result<bool> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|_e| DevEnvError::NetworkUnavailable)?;

    let urls = vec![
        "https://github.com",
        "https://dl.google.com",
        "https://go.dev",
    ];

    for url in urls.iter() {
        let req = client.request(reqwest::Method::HEAD, *url);
        match req.send() {
            Ok(resp) => {
                if resp.status().is_success() {
                    log::info!("Network OK: {} is reachable", url);
                    return Ok(true);
                }
            }
            _ => continue,
        }
    }

    Err(DevEnvError::NetworkUnavailable)
}

pub fn check_url_accessible(url: &str, timeout_secs: u64) -> bool {
    let client = match reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
    {
        Ok(c) => c,
        Err(_) => return false,
    };

    match client.request(reqwest::Method::HEAD, url).send() {
        Ok(resp) => resp.status().is_success(),
        Err(_) => false,
    }
}
