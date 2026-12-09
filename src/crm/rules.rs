//! Validation shared by the record forms (PHP `OwnerValidationRules`, `RecordReferenceRules`, `Rules\Visible`).

use laravel::prelude::*;
use laravel::validation::{Field, InputValue, Rule, RuleError, Rules, ValidationRule};

use super::RecordType;
use crate::i18n::t;
use crate::models::User;

/// The signed-in user, for a form's request-dependent rules.
pub async fn user(request: &Request) -> laravel::Result<User> {
    request.user::<User>().await?.or_abort(401)
}

/// Any signed-in user may submit a record form, but on a record's own route (`/accounts/{account}`) the record must
/// be one they can see: otherwise it's a 404 before validation, as PHP's route binding through the visibility scope
/// gave.
pub async fn authorize_record(request: &Request, kind: RecordType) -> laravel::Result<bool> {
    let Some(user) = request.user::<User>().await? else {
        return Ok(false);
    };
    if let Some(id) = request.route(kind.alias()) {
        let visible = match id.parse() {
            Ok(id) => kind.is_visible_to(id, &user).await?,
            Err(_) => false,
        };
        laravel::abort_unless(visible, 404)?;
    }
    Ok(true)
}

/// The rules every record form adds: an owner the user may assign, and the type's custom fields.
pub async fn record_form(kind: RecordType, request: &Request, rules: Rules) -> laravel::Result<Rules> {
    let user = user(request).await?;
    super::custom_fields::rules(kind, owner(rules, &user).await?).await
}

/// A record's owner must be someone whose records the current user can see, so a rep can't hand a record to
/// another team.
pub async fn owner(rules: Rules, user: &User) -> laravel::Result<Rules> {
    let ids = user
        .assignable_owners()
        .await?
        .into_iter()
        .map(|owner| owner.id)
        .collect();
    Ok(rules.field("owner_id", [Rule::custom(Among(ids))]))
}

/// The type alias names a record type and the id a record of it the user can see.
pub fn reference(rules: Rules, type_field: &'static str, id_field: &str, user: &User) -> Rules {
    rules
        .field(type_field, [Rule::one_of(RecordType::ALL.map(RecordType::alias))])
        .field(
            id_field,
            [
                Rule::required_with([type_field]),
                Rule::custom(Visible::by(type_field, user, "Choose a record you can see.")),
            ],
        )
}

pub fn as_id(value: &InputValue) -> Option<u64> {
    value
        .as_number()
        .and_then(|number| number.as_u64())
        .or_else(|| value.as_str()?.trim().parse().ok())
}

/// One of a fixed set of ids.
pub struct Among(pub Vec<u64>);

impl ValidationRule for Among {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(as_id) {
            Some(id) if self.0.contains(&id) => Ok(()),
            _ => Err(field.reject("The selected :attribute is invalid.")),
        }
    }
}

enum Target {
    Kind(RecordType),
    TypeField(&'static str),
}

/// The id names a live record the user can see; one outside their view fails like a missing one.
pub struct Visible {
    target: Target,
    user: User,
    message: &'static str,
}

impl Visible {
    pub fn of(kind: RecordType, user: &User, message: &'static str) -> Self {
        Self {
            target: Target::Kind(kind),
            user: user.clone(),
            message,
        }
    }

    /// The record type comes from a sibling field holding its alias (`regarding_type`).
    pub fn by(type_field: &'static str, user: &User, message: &'static str) -> Self {
        Self {
            target: Target::TypeField(type_field),
            user: user.clone(),
            message,
        }
    }
}

impl ValidationRule for Visible {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let kind = match self.target {
            Target::Kind(kind) => Some(kind),
            Target::TypeField(name) => field.get(name).and_then(InputValue::as_str).and_then(RecordType::parse),
        };
        let (Some(kind), Some(id)) = (kind, field.value.and_then(as_id)) else {
            return Err(RuleError::invalid(t(self.message)));
        };
        if kind.is_visible_to(id, &self.user).await? {
            Ok(())
        } else {
            Err(RuleError::invalid(t(self.message)))
        }
    }
}

/// A `datetime-local` value (`2026-10-07T09:30`), a date, or an RFC 3339 timestamp.
pub struct LocalDateTime;

impl ValidationRule for LocalDateTime {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field
            .value
            .and_then(InputValue::as_str)
            .and_then(crate::clock::parse_local)
        {
            Some(_) => Ok(()),
            None => Err(field.reject("The :attribute field must be a valid date.")),
        }
    }
}
