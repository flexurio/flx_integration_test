use crate::scenario::HttpMethod;
use anyhow::{Context as _, Result};
use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

pub struct StepResponse {
    pub status: u16,
    pub body: Option<Value>,
}

/// A resolved multipart field ready to be sent — file paths already made
/// absolute and template variables already substituted.
pub enum MultipartPart {
    Text(String),
    File {
        path: PathBuf,
        file_name: Option<String>,
        content_type: Option<String>,
    },
}

/// Sends a single HTTP request for a scenario step and returns its status
/// code plus JSON body (if the response had one and it parsed as JSON).
/// `multipart` and `body` are mutually exclusive; when both are absent no
/// request body is sent.
pub async fn execute(
    client: &Client,
    method: &HttpMethod,
    url: &str,
    headers: &HashMap<String, String>,
    body: Option<&Value>,
    multipart: Option<&HashMap<String, MultipartPart>>,
) -> Result<StepResponse> {
    let mut request = client.request(method.to_reqwest(), url);

    for (key, value) in headers {
        request = request.header(key, value);
    }

    if let Some(fields) = multipart {
        let mut form = reqwest::multipart::Form::new();
        for (name, field) in fields {
            let part = match field {
                MultipartPart::Text(text) => reqwest::multipart::Part::text(text.clone()),
                MultipartPart::File { path, file_name, content_type } => {
                    let bytes = tokio::fs::read(path).await.with_context(|| {
                        format!("failed to read multipart file `{}` for field `{name}`", path.display())
                    })?;
                    let resolved_name = file_name.clone().unwrap_or_else(|| {
                        path.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string()
                    });
                    let mut part = reqwest::multipart::Part::bytes(bytes).file_name(resolved_name);
                    if let Some(mime) = content_type {
                        part = part.mime_str(mime)?;
                    }
                    part
                }
            };
            form = form.part(name.clone(), part);
        }
        request = request.multipart(form);
    } else if let Some(body) = body {
        request = request.json(body);
    }

    let response = request.send().await?;
    let status = response.status().as_u16();
    let body = response.json::<Value>().await.ok();

    Ok(StepResponse { status, body })
}
