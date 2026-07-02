use crate::context::Context;
use anyhow::{anyhow, Result};
use serde_json::Value;

const VAR_PREFIX: &str = "{{";
const VAR_SUFFIX: &str = "}}";

/// Replaces every `{{var_name}}` occurrence in `input` with the value of
/// `var_name` looked up in `ctx`. Returns an error if a referenced variable
/// was never captured.
pub fn substitute_str(input: &str, ctx: &Context) -> Result<String> {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(start) = rest.find(VAR_PREFIX) {
        let Some(end_rel) = rest[start..].find(VAR_SUFFIX) else {
            result.push_str(rest);
            return Ok(result);
        };
        let end = start + end_rel;

        result.push_str(&rest[..start]);
        let var_name = rest[start + VAR_PREFIX.len()..end].trim();
        let value = ctx
            .get_var(var_name)
            .ok_or_else(|| anyhow!("unresolved template variable `{{{{{var_name}}}}}`"))?;
        result.push_str(&value_to_plain_string(value));

        rest = &rest[end + VAR_SUFFIX.len()..];
    }

    result.push_str(rest);
    Ok(result)
}

/// Same as `substitute_str` but walks a whole JSON value, substituting
/// inside every string leaf while leaving numbers/bools/null untouched.
pub fn substitute_value(value: &Value, ctx: &Context) -> Result<Value> {
    match value {
        Value::String(s) => Ok(Value::String(substitute_str(s, ctx)?)),
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(substitute_value(item, ctx)?);
            }
            Ok(Value::Array(out))
        }
        Value::Object(map) => {
            let mut out = serde_json::Map::with_capacity(map.len());
            for (key, val) in map {
                out.insert(key.clone(), substitute_value(val, ctx)?);
            }
            Ok(Value::Object(out))
        }
        other => Ok(other.clone()),
    }
}

fn value_to_plain_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ctx_with_user_id(id: i64) -> Context {
        let mut ctx = Context::new();
        ctx.set_var("user_id".to_string(), json!(id));
        ctx
    }

    #[test]
    fn substitutes_variable_in_endpoint() {
        let ctx = ctx_with_user_id(42);
        let endpoint = substitute_str("/users/{{user_id}}", &ctx).unwrap();
        assert_eq!(endpoint, "/users/42");
    }

    #[test]
    fn substitutes_variable_in_nested_body() {
        let ctx = ctx_with_user_id(42);
        let body = json!({ "user": { "id": "{{user_id}}" } });
        let substituted = substitute_value(&body, &ctx).unwrap();
        assert_eq!(substituted, json!({ "user": { "id": "42" } }));
    }

    #[test]
    fn unresolved_variable_is_an_error() {
        let ctx = Context::new();
        let result = substitute_str("/users/{{missing_var}}", &ctx);
        assert!(result.is_err());
    }
}
