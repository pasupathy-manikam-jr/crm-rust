//! PHP `FieldDefinitionController` and `FieldDefinitionRequest` (`can:manage-users`). Inactive hides a field but
//! keeps stored values; delete removes the field and its values. Record type and field type are fixed once created,
//! so stored values never change meaning.

use laravel::db::{self, col, values};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidatesRequest, ValidationRule};
use serde_json::{Value, json};

use crate::crm::{self, RecordType};
use crate::i18n::{t, tr};
use crate::models::FieldDefinition;

/// PHP `CustomFieldType`, with its labels.
const TYPES: [(&str, &str); 6] = [
    ("text", "Text"),
    ("textarea", "Long text"),
    ("number", "Number"),
    ("date", "Date"),
    ("checkbox", "Yes / no"),
    ("select", "Dropdown"),
];

#[laravel::input]
pub struct FieldForm {
    entity: Option<String>,
    r#type: Option<String>,
    #[validate(required, max_length(100))]
    label: String,
    /// A dropdown's choices, one per line.
    options: Option<String>,
    required: Option<String>,
    active: Option<String>,
}

impl FieldForm {
    fn choices(&self) -> Vec<String> {
        choices(self.options.as_deref().unwrap_or_default())
    }

    fn is_required(&self) -> bool {
        self.required.as_deref() == Some("yes")
    }

    fn is_active(&self) -> bool {
        self.active.as_deref().unwrap_or("active") == "active"
    }
}

impl ValidatesRequest for FieldForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let editing: Option<FieldDefinition> = match request.route("field_definition") {
            Some(_) => Some(request.model("field_definition").await?),
            None => None,
        };
        let rules = match &editing {
            None => rules
                .field(
                    "entity",
                    [Rule::required(), Rule::one_of(RecordType::ALL.map(RecordType::alias))],
                )
                .field("type", [Rule::required(), Rule::one_of(TYPES.map(|(value, _)| value))]),
            Some(_) => rules
                .field("entity", [Rule::prohibited()])
                .field("type", [Rule::prohibited()]),
        };
        let kind = editing.map_or_else(|| self.r#type.clone().unwrap_or_default(), |field| field.kind);
        Ok(rules.field(
            "options",
            [Rule::custom(Choices {
                dropdown: kind == "select",
            })],
        ))
    }
}

pub async fn index() -> laravel::Result<Page> {
    let fields = FieldDefinition::query()
        .order_by(FieldDefinition::entity)
        .order_by(FieldDefinition::position)
        .order_by(FieldDefinition::id)
        .get()
        .await?;
    let types: Vec<Value> = TYPES
        .iter()
        .map(|(value, label)| json!({ "value": value, "label": t(label) }))
        .collect();

    Ok(inertia::render(
        "custom-fields/index",
        props! { fields => fields, types => types },
    ))
}

pub async fn store(Valid(input): Valid<FieldForm>) -> laravel::Result<Redirect> {
    let entity = input.entity.clone().unwrap_or_default();
    let key = unique_key(&entity, &input.label).await?;
    let position: u16 = FieldDefinition::query()
        .filter(FieldDefinition::entity.eq(&entity))
        .max(FieldDefinition::position)
        .await?
        .unwrap_or(0)
        + 1;
    let field = create!(FieldDefinition {
        entity,
        key,
        label: &input.label,
        kind: input.r#type.clone().unwrap_or_default(),
        options: json!(input.choices()),
        required: input.is_required(),
        position,
        active: input.is_active(),
    })
    .await?;
    crm::toast("success", tr(":name added.", &[("name", &field.label)]))?;

    Ok(Redirect::back())
}

pub async fn update(
    mut field_definition: FieldDefinition,
    Valid(input): Valid<FieldForm>,
) -> laravel::Result<Redirect> {
    update!(field_definition {
        label: &input.label,
        options: json!(input.choices()),
        required: input.is_required(),
        active: input.is_active(),
    })
    .await?;
    crm::toast("success", tr(":name updated.", &[("name", &field_definition.label)]))?;

    Ok(Redirect::back())
}

/// Removes the field and wipes its stored value from every record of that type. (To hide a field but keep the
/// values, set it Inactive instead.)
pub async fn destroy(field_definition: FieldDefinition) -> laravel::Result<Redirect> {
    let label = field_definition.label.clone();
    let path = format!("$.\"{}\"", field_definition.key);
    let table = RecordType::parse(&field_definition.entity).map(RecordType::table);
    db::transaction(async |_| {
        if let Some(table) = table {
            db::table(table)
                .filter(col("custom_fields").is_not_null())
                .update(values! { custom_fields: db::raw!("json_remove(custom_fields, {path})") })
                .await?;
        }
        field_definition.delete().await
    })
    .await?;
    crm::toast("success", tr(":name deleted.", &[("name", &label)]))?;

    Ok(Redirect::back())
}

/// The label as a snake_case key, numbered when the record type already has it (`fleet_size`, `fleet_size_2`).
async fn unique_key(entity: &str, label: &str) -> laravel::Result<String> {
    let base: String = label.ascii().slug_with("_").chars().take(50).collect();
    let base = if base.is_empty() { "field".to_owned() } else { base };
    let mut key = base.clone();
    for n in 2.. {
        let taken = FieldDefinition::query()
            .filter(FieldDefinition::entity.eq(entity) & FieldDefinition::key.eq(&key))
            .exists()
            .await?;
        if !taken {
            break;
        }
        key = format!("{base}_{n}");
    }
    Ok(key)
}

/// The non-blank lines, trimmed, without repeats.
fn choices(text: &str) -> Vec<String> {
    let mut choices: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if !choices.iter().any(|choice| choice == line) {
            choices.push(line.to_owned());
        }
    }
    choices
}

/// Dropdowns need 1 to 100 choices of at most 100 characters; other types take none.
struct Choices {
    dropdown: bool,
}

impl ValidationRule for Choices {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let choices = choices(field.value.and_then(|value| value.as_str()).unwrap_or_default());
        match (self.dropdown, choices.len()) {
            (true, 0) => Err(field.reject(t("List at least one choice, one per line."))),
            (true, 101..) => Err(field.reject("The :attribute field must not have more than 100 items.")),
            (false, 1..) => Err(field.reject(t("Only dropdown fields have choices."))),
            _ => match choices.iter().position(|choice| choice.chars().count() > 100) {
                Some(index) => Err(field.reject(format!(
                    "The :attribute.{index} field must not be greater than 100 characters."
                ))),
                None => Ok(()),
            },
        }
    }

    fn implicit(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::choices;

    #[test]
    fn choices_are_trimmed_lines_without_blanks_or_repeats() {
        assert_eq!(choices(" North\r\n\nSouth\nNorth \n"), ["North", "South"]);
    }
}
