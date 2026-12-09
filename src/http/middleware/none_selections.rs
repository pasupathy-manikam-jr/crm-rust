use laravel::http::{Next, Request, Response, middleware};
use serde_json::Value;

/// Pickers post "none" for "no choice" (a select can't post an empty option); these fields take it as null, as PHP's
/// `NullsNoneSelections` and `CustomFieldRules::nullNoneCustomFields` did. Text fields are left alone.
const PICKERS: [&str; 6] = ["account_id", "contact_id", "deal_id", "quote_id", "source", "team_id"];

#[middleware]
pub async fn null_none_selections(mut request: Request, next: Next) -> Response {
    request.transform_input(|input| {
        for field in PICKERS {
            if let Some(value) = input.get_mut(field).filter(|value| is_none(value)) {
                *value = Value::Null;
            }
        }
        if let Some(Value::Object(custom)) = input.get_mut("custom_fields") {
            custom
                .values_mut()
                .filter(|value| is_none(value))
                .for_each(|value| *value = Value::Null);
        }
    });

    next.run(request).await
}

fn is_none(value: &Value) -> bool {
    value.as_str() == Some("none")
}
