//! Admin-defined field values on a record's `custom_fields` JSON (PHP `FieldDefinition`, `CustomFieldRules`,
//! `CrmRecord::customFields`).

use std::collections::HashMap;

use laravel::time::civil::Date;
use laravel::validation::{Field, InputValue, Rule, RuleError, Rules, ValidationRule};
use serde_json::{Map, Value};

use super::RecordType;
use crate::models::FieldDefinition;

/// The values a form posts as `custom_fields[key]`.
pub type Submitted = HashMap<String, Value>;

/// Active fields for one record type, in display order.
pub async fn active_for(kind: RecordType) -> laravel::Result<Vec<FieldDefinition>> {
    FieldDefinition::query()
        .filter(FieldDefinition::entity.eq(kind.alias()) & FieldDefinition::active.eq(true))
        .order_by(FieldDefinition::position)
        .order_by(FieldDefinition::id)
        .get()
        .await
}

/// A rule per active field, reported as `custom_fields.<key>` under the field's label.
pub async fn rules(kind: RecordType, rules: Rules) -> laravel::Result<Rules> {
    Ok(active_for(kind).await?.into_iter().fold(rules, |rules, field| {
        let path = format!("custom_fields.{}", field.key);
        let label = field.label.clone();
        rules
            .field(path.clone(), [Rule::custom(Valid(field))])
            .label(path, label)
    }))
}

/// The stored JSON after a form save: submitted values for the type's fields (active or not) are normalised and
/// merged over what's stored, so a value for a field since deactivated (and so missing from the form) is kept.
pub async fn merge(kind: RecordType, current: Option<&Value>, submitted: Option<&Submitted>) -> laravel::Result<Value> {
    let mut stored: Map<String, Value> = current.and_then(Value::as_object).cloned().unwrap_or_default();
    if let Some(submitted) = submitted.filter(|submitted| !submitted.is_empty()) {
        let fields = FieldDefinition::query()
            .filter(FieldDefinition::entity.eq(kind.alias()))
            .get()
            .await?;
        for field in fields {
            if let Some(value) = submitted.get(&field.key) {
                stored.insert(field.key.clone(), normalize(&field.kind, value));
            }
        }
    }
    Ok(Value::Object(stored))
}

/// The value as stored: numbers as numbers, yes/no as booleans, blanks as null.
pub fn normalize(kind: &str, value: &Value) -> Value {
    let text = match value {
        Value::Null => return Value::Null,
        Value::String(text) if text.trim().is_empty() => return Value::Null,
        Value::String(text) => text.trim().to_owned(),
        other => other.to_string(),
    };
    match kind {
        "number" => text
            .parse::<i64>()
            .map(Value::from)
            .or_else(|_| text.parse::<f64>().map(Value::from))
            .unwrap_or(Value::Null),
        "checkbox" => Value::Bool(matches!(text.to_lowercase().as_str(), "1" | "true" | "on" | "yes")),
        _ => value.clone(),
    }
}

/// PHP `FieldDefinition::rules()`.
struct Valid(FieldDefinition);

impl ValidationRule for Valid {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let text = match field.value {
            None | Some(InputValue::Null) => None,
            Some(InputValue::String(text)) if text.trim().is_empty() => None,
            Some(InputValue::String(text)) => Some(text.clone()),
            Some(InputValue::Number(number)) => Some(number.as_str().to_owned()),
            Some(InputValue::Bool(flag)) => Some(if *flag { "1" } else { "0" }.to_owned()),
            Some(_) => return Err(field.reject("The :attribute field is invalid.")),
        };
        let Some(text) = text else {
            return match self.0.required {
                true => Err(field.reject("The :attribute field is required.")),
                false => Ok(()),
            };
        };
        let options = || -> Vec<String> {
            self.0
                .options
                .as_ref()
                .and_then(|options| serde_json::from_value(options.clone()).ok())
                .unwrap_or_default()
        };
        let problem = match self.0.kind.as_str() {
            "text" if text.chars().count() > 255 => {
                Some("The :attribute field must not be greater than 255 characters.")
            }
            "textarea" if text.chars().count() > 5000 => {
                Some("The :attribute field must not be greater than 5000 characters.")
            }
            "number" => match text.parse::<f64>() {
                Ok(number) if number.is_finite() && number <= 999_999_999_999.0 => None,
                Ok(number) if number.is_finite() => Some("The :attribute field must not be greater than 999999999999."),
                _ => Some("The :attribute field must be a number."),
            },
            "date" => text
                .parse::<Date>()
                .is_err()
                .then_some("The :attribute field must be a valid date."),
            "checkbox" => (!matches!(text.as_str(), "0" | "1" | "true" | "false"))
                .then_some("The :attribute field must be true or false."),
            "select" => (!options().contains(&text)).then_some("The selected :attribute is invalid."),
            _ => None,
        };
        problem.map_or(Ok(()), |message| Err(field.reject(message)))
    }

    fn implicit(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::normalize;

    #[test]
    fn values_are_stored_typed() {
        assert_eq!(normalize("number", &json!("42")), json!(42));
        assert_eq!(normalize("number", &json!("4.5")), json!(4.5));
        assert_eq!(normalize("checkbox", &json!("1")), json!(true));
        assert_eq!(normalize("checkbox", &json!("0")), json!(false));
        assert_eq!(normalize("text", &json!("")), json!(null));
        assert_eq!(normalize("select", &json!("Gold")), json!("Gold"));
    }
}
