//! What CSV import and export know about each record type (PHP `CsvSchema`): its columns, their import rules and
//! which columns the list search box matches; plus reading and writing CSV as PHP's `fgetcsv`/`fputcsv` did.

use serde_json::Value;

use super::options::{LEAD_SOURCES, LEAD_STATUSES};
use super::{RecordType, custom_fields};
use crate::models::FieldDefinition;

/// How a column's imported value is checked.
pub enum Check {
    Text(usize),
    Email,
    Url,
    OneOf(Vec<&'static str>),
    Custom(Box<FieldDefinition>),
}

pub struct Column {
    /// The record's field, or `custom:<key>` for a custom field.
    pub field: String,
    pub label: String,
    pub required: bool,
    pub check: Check,
}

/// Importable columns for the type, then its active custom fields as `custom:<key>`. `account` on contacts is
/// matched to a visible account by name.
pub async fn columns(kind: RecordType) -> laravel::Result<Vec<Column>> {
    let builtin = |field: &str, label: &str, required: bool, check: Check| Column {
        field: field.to_owned(),
        label: label.to_owned(),
        required,
        check,
    };
    let mut columns = match kind {
        RecordType::Account => vec![
            builtin("name", "Company name", true, Check::Text(255)),
            builtin("industry", "Industry", false, Check::Text(255)),
            builtin("website", "Website", false, Check::Url),
            builtin("phone", "Phone", false, Check::Text(50)),
            builtin("email", "Email", false, Check::Email),
            builtin("billing_address", "Billing address", false, Check::Text(1000)),
            builtin("shipping_address", "Shipping address", false, Check::Text(1000)),
        ],
        RecordType::Contact => vec![
            builtin("first_name", "First name", true, Check::Text(255)),
            builtin("last_name", "Last name", true, Check::Text(255)),
            builtin("job_title", "Job title", false, Check::Text(255)),
            builtin("email", "Email", false, Check::Email),
            builtin("phone", "Phone", false, Check::Text(50)),
            builtin("account", "Account", false, Check::Text(255)),
        ],
        _ => vec![
            builtin("first_name", "First name", true, Check::Text(255)),
            builtin("last_name", "Last name", true, Check::Text(255)),
            builtin("company", "Company", false, Check::Text(255)),
            builtin("job_title", "Job title", false, Check::Text(255)),
            builtin("email", "Email", false, Check::Email),
            builtin("phone", "Phone", false, Check::Text(50)),
            builtin("source", "Source", false, Check::OneOf(LEAD_SOURCES.to_vec())),
            // Only conversion marks a lead converted.
            builtin(
                "status",
                "Status",
                false,
                Check::OneOf(
                    LEAD_STATUSES
                        .into_iter()
                        .filter(|status| *status != "converted")
                        .collect(),
                ),
            ),
        ],
    };
    columns.extend(custom_fields::active_for(kind).await?.into_iter().map(|field| Column {
        field: format!("custom:{}", field.key),
        label: field.label.clone(),
        required: field.required,
        check: Check::Custom(Box::new(field)),
    }));
    Ok(columns)
}

/// Columns the list search box matches, for export's `search` filter.
pub fn searchable(kind: RecordType) -> &'static [&'static str] {
    match kind {
        RecordType::Account => &["name", "email", "phone", "industry"],
        RecordType::Contact => &["first_name", "last_name", "email", "phone", "job_title"],
        _ => &["first_name", "last_name", "company", "email", "phone"],
    }
}

impl Column {
    /// The first problem with an imported value, as Laravel's validator words it for a field named by its key.
    pub fn problem(&self, value: Option<&str>) -> Option<String> {
        let attribute = self.field.replace('_', " ");
        let message = |text: &str| Some(text.replace(":attribute", &attribute));
        if let Check::Custom(field) = &self.check {
            return custom_fields::problem(field, value).and_then(message);
        }
        let Some(value) = value else {
            return if self.required {
                message("The :attribute field is required.")
            } else {
                None
            };
        };
        let max = match &self.check {
            Check::Text(max) => Some(*max),
            Check::Email | Check::Url => Some(255),
            _ => None,
        };
        if let Some(max) = max.filter(|max| value.chars().count() > *max) {
            return message(&format!(
                "The :attribute field must not be greater than {max} characters."
            ));
        }
        match &self.check {
            Check::Email if !is_email(value) => message("The :attribute field must be a valid email address."),
            Check::Url if !is_url(value) => message("The :attribute field must be a valid URL."),
            Check::OneOf(values) if !values.contains(&value) => message("The selected :attribute is invalid."),
            _ => None,
        }
    }
}

// ponytail: loose checks (one @ with text either side; http(s) with a host), not PHP's RFC/URL validators.
fn is_email(value: &str) -> bool {
    match value.rsplit_once('@') {
        Some((local, domain)) => !local.is_empty() && !domain.is_empty() && !value.chars().any(char::is_whitespace),
        None => false,
    }
}

fn is_url(value: &str) -> bool {
    ["http://", "https://"].iter().any(|scheme| {
        value
            .strip_prefix(scheme)
            .is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/') && !rest.chars().any(char::is_whitespace))
    })
}

/// A stored value as an exported cell: yes/no custom fields as `Yes`/`No`, null as blank.
pub fn cell(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(flag) => if *flag { "Yes" } else { "No" }.to_owned(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// One CSV line as PHP's `fputcsv` (no escape character) writes it: a cell is quoted when it holds a comma, quote,
/// space, tab or line break.
pub fn line(cells: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let cells: Vec<String> = cells
        .into_iter()
        .map(|cell| {
            let cell = cell.as_ref();
            if cell.contains([',', '"', ' ', '\t', '\n', '\r']) {
                format!("\"{}\"", cell.replace('"', "\"\""))
            } else {
                cell.to_owned()
            }
        })
        .collect();
    format!("{}\n", cells.join(","))
}

/// The rows of a CSV file; quoted cells may hold commas, doubled quotes and line breaks. A blank line is an empty
/// row.
pub fn rows(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            (true, '"') => quoted = false,
            (true, c) => cell.push(c),
            (false, '"') => quoted = true,
            (false, ',') => row.push(std::mem::take(&mut cell)),
            (false, '\r') if chars.peek() == Some(&'\n') => {}
            (false, '\n' | '\r') => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            (false, c) => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_are_quoted_as_php_quotes_them() {
        assert_eq!(line(["Status", "Number of leads"]), "Status,\"Number of leads\"\n");
        assert_eq!(line(["a\"b", "", "1"]), "\"a\"\"b\",,1\n");
    }

    #[test]
    fn quoted_cells_keep_commas_quotes_and_line_breaks() {
        assert_eq!(
            rows("a,\"b, \"\"c\"\"\nd\"\r\n\nx,y"),
            [vec!["a", "b, \"c\"\nd"], vec![""], vec!["x", "y"]]
        );
    }

    #[test]
    fn emails_and_urls_are_checked_loosely() {
        assert!(is_email("ops@teraju.example"));
        assert!(!is_email("not-an-email"));
        assert!(is_url("https://teraju.example"));
        assert!(!is_url("teraju.example"));
    }
}
