use serde_json::Value;
use std::collections::HashMap;

/// Holds template variables captured from responses and the request bodies
/// sent by each step, so later steps can reference earlier ones.
#[derive(Default)]
pub struct Context {
    vars: HashMap<String, Value>,
    step_request_bodies: HashMap<String, Value>,
}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_var(&mut self, name: String, value: Value) {
        self.vars.insert(name, value);
    }

    pub fn get_var(&self, name: &str) -> Option<&Value> {
        self.vars.get(name)
    }

    pub fn record_request_body(&mut self, step_name: &str, body: Value) {
        self.step_request_bodies.insert(step_name.to_string(), body);
    }

    pub fn request_body_of(&self, step_name: &str) -> Option<&Value> {
        self.step_request_bodies.get(step_name)
    }
}

/// Extracts a nested field from a JSON value using a dot-separated path,
/// e.g. `"data.id"` looks up `value["data"]["id"]`.
pub fn extract_dot_path(value: &Value, path: &str) -> Option<Value> {
    let mut current = value;
    for part in path.split('.') {
        current = current.get(part)?;
    }
    Some(current.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_top_level_field() {
        let value = json!({ "id": 42 });
        assert_eq!(extract_dot_path(&value, "id"), Some(json!(42)));
    }

    #[test]
    fn extracts_nested_field() {
        let value = json!({ "data": { "id": 42 } });
        assert_eq!(extract_dot_path(&value, "data.id"), Some(json!(42)));
    }

    #[test]
    fn missing_field_returns_none() {
        let value = json!({ "id": 42 });
        assert_eq!(extract_dot_path(&value, "missing"), None);
    }
}
