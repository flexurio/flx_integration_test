use serde_json::Value;

#[derive(Debug)]
pub struct FieldMismatch {
    pub field: String,
    pub expected: Value,
    pub actual: Option<Value>,
}

#[derive(Debug, Default)]
pub struct CompareResult {
    pub mismatches: Vec<FieldMismatch>,
}

impl CompareResult {
    pub fn is_match(&self) -> bool {
        self.mismatches.is_empty()
    }
}

/// Compares only the given `fields` between `expected` and `actual`,
/// ignoring any other fields either object may carry (e.g. server-added
/// `id`/`created_at`).
pub fn partial_match(expected: &Value, actual: &Value, fields: &[String]) -> CompareResult {
    let mut mismatches = Vec::new();

    for field in fields {
        let expected_value = expected.get(field).cloned().unwrap_or(Value::Null);
        let actual_value = actual.get(field).cloned();

        let matches = actual_value.as_ref() == Some(&expected_value);
        if !matches {
            mismatches.push(FieldMismatch {
                field: field.clone(),
                expected: expected_value,
                actual: actual_value,
            });
        }
    }

    CompareResult { mismatches }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn matching_fields_produce_no_mismatches() {
        let expected = json!({ "name": "John Doe", "email": "john@example.com" });
        let actual = json!({ "id": 1, "name": "John Doe", "email": "john@example.com" });
        let result = partial_match(&expected, &actual, &["name".into(), "email".into()]);
        assert!(result.is_match());
    }

    #[test]
    fn differing_field_is_reported() {
        let expected = json!({ "name": "John Doe" });
        let actual = json!({ "name": "Someone Else" });
        let result = partial_match(&expected, &actual, &["name".into()]);
        assert!(!result.is_match());
        assert_eq!(result.mismatches[0].field, "name");
    }

    #[test]
    fn missing_actual_field_is_reported() {
        let expected = json!({ "name": "John Doe" });
        let actual = json!({});
        let result = partial_match(&expected, &actual, &["name".into()]);
        assert!(!result.is_match());
        assert_eq!(result.mismatches[0].actual, None);
    }
}
