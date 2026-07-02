use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

impl HttpMethod {
    pub fn to_reqwest(&self) -> reqwest::Method {
        match self {
            HttpMethod::Get => reqwest::Method::GET,
            HttpMethod::Post => reqwest::Method::POST,
            HttpMethod::Put => reqwest::Method::PUT,
            HttpMethod::Patch => reqwest::Method::PATCH,
            HttpMethod::Delete => reqwest::Method::DELETE,
            HttpMethod::Head => reqwest::Method::HEAD,
            HttpMethod::Options => reqwest::Method::OPTIONS,
        }
    }
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            HttpMethod::Get => "GET",
            HttpMethod::Post => "POST",
            HttpMethod::Put => "PUT",
            HttpMethod::Patch => "PATCH",
            HttpMethod::Delete => "DELETE",
            HttpMethod::Head => "HEAD",
            HttpMethod::Options => "OPTIONS",
        };
        write!(f, "{label}")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CompareSpec {
    pub against_step: String,
    pub fields: Vec<String>,
}

/// A single field of a `multipart` step body: either a plain text value, or
/// a file read from a path relative to the scenario JSON file.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum MultipartField {
    Text(String),
    File {
        file: String,
        #[serde(default)]
        file_name: Option<String>,
        #[serde(default)]
        content_type: Option<String>,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub struct Step {
    pub name: String,
    pub method: HttpMethod,
    pub endpoint: String,
    #[serde(default)]
    pub body: Option<Value>,
    /// Mutually exclusive with `body`. Sent as `multipart/form-data`.
    #[serde(default)]
    pub multipart: Option<HashMap<String, MultipartField>>,
    pub expect_status: u16,
    #[serde(default)]
    pub capture: HashMap<String, String>,
    #[serde(default)]
    pub compare: Option<CompareSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Scenario {
    pub config: Config,
    pub steps: Vec<Step>,
}
