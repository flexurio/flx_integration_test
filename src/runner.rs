use crate::compare::{self, CompareResult};
use crate::context::{extract_dot_path, Context};
use crate::http_client::{self, MultipartPart};
use crate::scenario::{HttpMethod, MultipartField, Scenario, Step};
use crate::template;
use anyhow::{anyhow, bail, Result};
use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct StepResult {
    pub name: String,
    pub method: HttpMethod,
    pub endpoint: String,
    pub expect_status: u16,
    pub actual_status: Option<u16>,
    pub compare: Option<CompareResult>,
    pub error: Option<String>,
}

impl StepResult {
    pub fn passed(&self) -> bool {
        self.error.is_none()
            && self.actual_status == Some(self.expect_status)
            && self.compare.as_ref().is_none_or(CompareResult::is_match)
    }
}

/// Runs every step of `scenario` in the order they appear in the JSON file.
/// `scenario_dir` is the directory the scenario JSON file lives in — relative
/// `multipart` file paths are resolved against it. A failing step does not
/// stop the run, so the report can surface every failure from a single
/// execution.
pub async fn run(client: &Client, scenario: &Scenario, scenario_dir: &Path) -> Vec<StepResult> {
    let mut ctx = Context::new();
    let mut results = Vec::with_capacity(scenario.steps.len());

    for step in &scenario.steps {
        results.push(run_step(client, scenario, step, scenario_dir, &mut ctx).await);
    }

    results
}

async fn run_step(
    client: &Client,
    scenario: &Scenario,
    step: &Step,
    scenario_dir: &Path,
    ctx: &mut Context,
) -> StepResult {
    let mut result = StepResult {
        name: step.name.clone(),
        method: step.method.clone(),
        endpoint: step.endpoint.clone(),
        expect_status: step.expect_status,
        actual_status: None,
        compare: None,
        error: None,
    };

    match run_step_inner(client, scenario, step, scenario_dir, ctx).await {
        Ok((status, compare)) => {
            result.actual_status = Some(status);
            result.compare = compare;
        }
        Err(err) => result.error = Some(err.to_string()),
    }

    result
}

async fn run_step_inner(
    client: &Client,
    scenario: &Scenario,
    step: &Step,
    scenario_dir: &Path,
    ctx: &mut Context,
) -> Result<(u16, Option<CompareResult>)> {
    if step.body.is_some() && step.multipart.is_some() {
        bail!("step `{}` cannot have both `body` and `multipart`", step.name);
    }

    let endpoint = template::substitute_str(&step.endpoint, ctx)?;
    let url = format!("{}{}", scenario.config.base_url.trim_end_matches('/'), endpoint);

    let body = match &step.body {
        Some(b) => Some(template::substitute_value(b, ctx)?),
        None => None,
    };

    let multipart = match &step.multipart {
        Some(fields) => Some(resolve_multipart(fields, scenario_dir, ctx)?),
        None => None,
    };

    let response = http_client::execute(
        client,
        &step.method,
        &url,
        &scenario.config.headers,
        body.as_ref(),
        multipart.as_ref(),
    )
    .await?;

    if let Some(sent_body) = &body {
        ctx.record_request_body(&step.name, sent_body.clone());
    } else if let Some(fields) = &multipart {
        ctx.record_request_body(&step.name, multipart_text_fields_as_json(fields));
    }

    if let Some(response_body) = &response.body {
        for (var_name, path) in &step.capture {
            let value = extract_dot_path(response_body, path)
                .ok_or_else(|| anyhow!("capture path `{path}` not found in response of step `{}`", step.name))?;
            ctx.set_var(var_name.clone(), value);
        }
    } else if !step.capture.is_empty() {
        bail!("step `{}` expects to capture values but response had no JSON body", step.name);
    }

    let compare_result = match &step.compare {
        Some(spec) => {
            let expected = ctx
                .request_body_of(&spec.against_step)
                .ok_or_else(|| anyhow!("no recorded request body for step `{}`", spec.against_step))?
                .clone();
            let actual = response
                .body
                .clone()
                .ok_or_else(|| anyhow!("step `{}` has no response body to compare", step.name))?;
            Some(compare::partial_match(&expected, &actual, &spec.fields))
        }
        None => None,
    };

    Ok((response.status, compare_result))
}

/// Resolves raw `MultipartField`s from the scenario JSON into ready-to-send
/// `MultipartPart`s: template variables substituted, file paths made
/// relative to `scenario_dir`.
fn resolve_multipart(
    fields: &HashMap<String, MultipartField>,
    scenario_dir: &Path,
    ctx: &Context,
) -> Result<HashMap<String, MultipartPart>> {
    let mut resolved = HashMap::with_capacity(fields.len());

    for (name, field) in fields {
        let resolved_field = match field {
            MultipartField::Text(text) => MultipartPart::Text(template::substitute_str(text, ctx)?),
            MultipartField::File { file, file_name, content_type } => {
                let templated_path = template::substitute_str(file, ctx)?;
                let file_name = match file_name {
                    Some(f) => Some(template::substitute_str(f, ctx)?),
                    None => None,
                };
                MultipartPart::File {
                    path: resolve_path(scenario_dir, &templated_path),
                    file_name,
                    content_type: content_type.clone(),
                }
            }
        };
        resolved.insert(name.clone(), resolved_field);
    }

    Ok(resolved)
}

fn resolve_path(base_dir: &Path, raw: &str) -> PathBuf {
    let candidate = Path::new(raw);
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        base_dir.join(candidate)
    }
}

/// Multipart file fields aren't JSON-comparable, so only text fields are
/// recorded for later `compare.against_step` lookups.
fn multipart_text_fields_as_json(fields: &HashMap<String, MultipartPart>) -> Value {
    let map: serde_json::Map<String, Value> = fields
        .iter()
        .filter_map(|(k, v)| match v {
            MultipartPart::Text(t) => Some((k.clone(), Value::String(t.clone()))),
            MultipartPart::File { .. } => None,
        })
        .collect();
    Value::Object(map)
}
