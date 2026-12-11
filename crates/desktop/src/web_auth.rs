use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

const SUCCESS_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <title>Comet Desktop — Connected</title>
  <style>
    body { margin: 0; min-height: 100vh; display: flex; align-items: center; justify-content: center; background: #09090c; color: #e2e3f0; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; }
    .card { width: 100%; max-width: 420px; padding: 36px 32px; border-radius: 24px; background: #121116; border: 1px solid rgba(255,255,255,0.08); text-align: center; }
    .badge { display: inline-flex; align-items: center; justify-content: center; width: 48px; height: 48px; border-radius: 16px; background: rgba(110,231,183,0.14); color: #6ee7b7; font-size: 22px; font-weight: 700; margin-bottom: 18px; }
    h1 { margin: 0 0 8px; font-size: 20px; font-weight: 600; color: #ffffff; }
    p { margin: 0; font-size: 14px; line-height: 1.6; color: #9c9db6; }
  </style>
</head>
<body>
  <div class="card">
    <div class="badge">&#10003;</div>
    <h1>Signed in to Comet Desktop</h1>
    <p>You can close this tab and return to the Comet Desktop app.</p>
  </div>
</body>
</html>"#;

const ERROR_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <title>Comet Desktop — Sign-in Failed</title>
  <style>
    body { margin: 0; min-height: 100vh; display: flex; align-items: center; justify-content: center; background: #09090c; color: #e2e3f0; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; }
    .card { width: 100%; max-width: 420px; padding: 36px 32px; border-radius: 24px; background: #121116; border: 1px solid rgba(253,164,175,0.28); text-align: center; }
    h1 { margin: 0 0 8px; font-size: 20px; font-weight: 600; color: #ffffff; }
    p { margin: 0; font-size: 14px; line-height: 1.6; color: #fda4af; }
  </style>
</head>
<body>
  <div class="card">
    <h1>Authorization failed</h1>
    <p>Invalid or expired sign-in state. Please try again from Comet Desktop.</p>
  </div>
</body>
</html>"#;

fn generate_state() -> String {
    let mut out = String::with_capacity(32);
    for i in 0..2u64 {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(i);
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn parse_callback_query(request_line: &str) -> Option<(String, String)> {
    let path = request_line.split_whitespace().nth(1)?;
    let (route, query) = path.split_once('?')?;
    if route != "/callback" {
        return None;
    }
    let mut token = None;
    let mut state = None;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            match k {
                "token" => token = Some(percent_decode(v)),
                "state" => state = Some(percent_decode(v)),
                _ => {}
            }
        }
    }
    Some((token?, state?))
}

pub fn open_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .map_err(|e| format!("Failed to open browser: {e}"))?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Failed to open browser: {e}"))?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Failed to open browser: {e}"))?;
        Ok(())
    }
}

async fn write_http_response(stream: &mut tokio::net::TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes()).await;
    let _ = stream.shutdown().await;
}

pub async fn run_browser_login(
    api_url: String,
    mut cancel_rx: oneshot::Receiver<()>,
) -> Result<String, String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Failed to start local auth listener: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read local auth port: {e}"))?
        .port();
    let expected_state = generate_state();

    let auth_url = format!(
        "{}/desktop-auth?port={port}&state={expected_state}",
        api_url.trim_end_matches('/')
    );
    open_browser(&auth_url)?;

    let deadline = tokio::time::sleep(Duration::from_secs(300));
    tokio::pin!(deadline);

    loop {
        let (mut stream, _) = tokio::select! {
            _ = &mut cancel_rx => return Err("Browser sign-in cancelled.".to_string()),
            _ = &mut deadline => return Err("Browser sign-in timed out. Please try again.".to_string()),
            accepted = listener.accept() => {
                accepted.map_err(|e| format!("Auth listener error: {e}"))?
            }
        };

        let mut buf = [0u8; 4096];
        let n = match stream.read(&mut buf).await {
            Ok(n) if n > 0 => n,
            _ => continue,
        };
        let req = String::from_utf8_lossy(&buf[..n]);
        let first_line = req.lines().next().unwrap_or_default();

        match parse_callback_query(first_line) {
            Some((token, state)) if state == expected_state && !token.trim().is_empty() => {
                write_http_response(&mut stream, "200 OK", SUCCESS_HTML).await;
                return Ok(token);
            }
            Some(_) => {
                write_http_response(&mut stream, "400 Bad Request", ERROR_HTML).await;
                return Err("Browser sign-in state mismatch. Please try again.".to_string());
            }
            None => {
                write_http_response(&mut stream, "404 Not Found", "").await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_callback_query_and_decodes() {
        let req = "GET /callback?token=cmt_abc%2B123&state=deadbeef HTTP/1.1";
        let parsed = parse_callback_query(req);
        assert_eq!(parsed, Some(("cmt_abc+123".into(), "deadbeef".into())));
    }

    #[test]
    fn ignores_non_callback_paths() {
        assert_eq!(parse_callback_query("GET /favicon.ico HTTP/1.1"), None);
    }
}
