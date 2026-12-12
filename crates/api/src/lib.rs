use rustforge_core::{error, origin, Profile, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

pub fn panel_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .user_agent("RustForge/0.1")
        .build()
        .map_err(error)
}

#[derive(Deserialize)]
pub struct Upload {
    field: String,
    name: String,
    bytes: Vec<u8>,
}

#[derive(Serialize)]
pub struct PanelResponse {
    pub status: u16,
    pub kind: String,
    pub body: Value,
}

pub async fn panel(
    http: &reqwest::Client,
    profile: &Profile,
    key: &str,
    method: &str,
    route: &str,
    body: Option<Value>,
    upload: Option<Upload>,
) -> Result<PanelResponse> {
    if profile.mode != "panel" {
        return Err("Select an RSM Web instance.".into());
    }
    let base = origin(&profile.panel_url, &["https"])?;
    let url = base.join(route).map_err(error)?;
    if url.origin() != base.origin() || !url.path().starts_with("/api/") || url.fragment().is_some()
    {
        return Err("Use an /api/ route on the configured RSM Web server.".into());
    }
    let method = match method {
        "GET" => reqwest::Method::GET,
        "POST" => reqwest::Method::POST,
        "PUT" => reqwest::Method::PUT,
        "PATCH" => reqwest::Method::PATCH,
        "DELETE" => reqwest::Method::DELETE,
        _ => return Err("Unsupported HTTP method.".into()),
    };
    let trusted_client;
    let client = if profile.panel_ca.trim().is_empty() {
        http
    } else {
        trusted_client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(30))
            .user_agent("RustForge/0.1")
            .add_root_certificate(
                reqwest::Certificate::from_pem(profile.panel_ca.as_bytes()).map_err(error)?,
            )
            .build()
            .map_err(error)?;
        &trusted_client
    };
    let mut request = client.request(method, url).bearer_auth(key);
    if let Some(upload) = upload {
        if upload.bytes.len() > 32 * 1024 * 1024 {
            return Err("Upload exceeds 32 MiB.".into());
        }
        let mut form = reqwest::multipart::Form::new().part(
            upload.field,
            reqwest::multipart::Part::bytes(upload.bytes).file_name(upload.name),
        );
        if let Some(Value::Object(fields)) = body {
            for (key, value) in fields {
                form = form.text(
                    key,
                    value
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| value.to_string()),
                );
            }
        }
        request = request.multipart(form);
    } else if let Some(body) = body {
        request = request.json(&body);
    }
    let result = request
        .send()
        .await
        .map_err(|err| error(err.without_url()))?;
    let status = result.status().as_u16();
    let kind = result
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .to_owned();
    let bytes = limited(result, 32 * 1024 * 1024).await?;
    let body = if let Ok(value) = serde_json::from_slice(&bytes) {
        value
    } else if kind.starts_with("text/") || kind.is_empty() {
        json!(String::from_utf8_lossy(&bytes))
    } else {
        json!({"bytes": bytes})
    };
    Ok(PanelResponse { status, body, kind })
}

pub async fn limited(mut response: reqwest::Response, limit: usize) -> Result<Vec<u8>> {
    if response
        .content_length()
        .is_some_and(|size| size > limit as u64)
    {
        return Err("Response exceeds the configured size limit.".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|err| error(err.without_url()))?
    {
        if bytes.len() + chunk.len() > limit {
            return Err("Response exceeds the configured size limit.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

pub fn downloads() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent("RustForge/0.1")
        .https_only(true)
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(error)
}

pub async fn fetch(client: &reqwest::Client, url: &str, limit: usize) -> Result<Vec<u8>> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(error)?
        .error_for_status()
        .map_err(error)?;
    limited(response, limit).await
}
