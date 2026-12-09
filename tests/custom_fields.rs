mod support;

use app::models::{Account, FieldDefinition, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn field(
    key: &str,
    label: &str,
    kind: &str,
    required: bool,
    options: Option<Value>,
) -> laravel::Result<FieldDefinition> {
    create!(FieldDefinition {
        entity: "account",
        key,
        label,
        kind,
        options,
        required,
        active: true,
        position: 1u16
    })
    .await
}

#[laravel::test]
async fn values_are_validated_stored_typed_and_kept_when_a_field_is_deactivated(
    app: Application,
) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mut fleet = field("fleet_size", "Fleet size", "number", true, None).await?;
    field("tier", "Tier", "select", false, Some(json!(["Gold", "Silver"]))).await?;
    field("vip", "VIP", "checkbox", false, None).await?;
    let owner = crew.rep.id.to_string();
    let post = |values: [(&'static str, &'static str); 3]| {
        let mut form = vec![
            ("name".to_owned(), "Teraju".to_owned()),
            ("owner_id".to_owned(), owner.clone()),
        ];
        form.extend(values.map(|(key, value)| (format!("custom_fields[{key}]"), value.to_owned())));
        app.post("/accounts").acting_as(&crew.rep).form(form)
    };

    post([("fleet_size", "many"), ("tier", "Bronze"), ("vip", "")])
        .await
        .assert_invalid_messages(&[("custom_fields.fleet_size", "The Fleet size field must be a number.")])
        .assert_invalid(&["custom_fields.tier"]);

    post([("fleet_size", "42"), ("tier", "Gold"), ("vip", "1")])
        .await
        .assert_valid(&["custom_fields.fleet_size"]);
    let account = Account::query().first_or_fail().await?;
    assert_eq!(
        account.custom_fields,
        Some(json!({ "fleet_size": 42, "tier": "Gold", "vip": true }))
    );

    update!(fleet { active: false }).await?;
    app.put(format!("/accounts/{}", account.id))
        .acting_as(&crew.rep)
        .form([
            ("name", "Teraju"),
            ("owner_id", owner.as_str()),
            ("custom_fields[tier]", "Silver"),
        ])
        .await
        .assert_valid(&["custom_fields.tier"]);
    let account = Account::find_or_fail(account.id).await?;
    assert_eq!(
        account.custom_fields,
        Some(json!({ "fleet_size": 42, "tier": "Silver", "vip": true }))
    );

    app.get(format!("/accounts/{}", account.id))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .equals(
            "history.0.changes.0",
            json!({ "field": "Tier", "from": "Gold", "to": "Silver" }),
        );
    Ok(())
}

#[laravel::test]
async fn lists_filter_by_dropdown_and_yes_no_fields_and_sort_numbers_numerically(
    app: Application,
) -> laravel::Result<()> {
    let crew = support::crew().await?;
    field("tier", "Tier", "select", false, Some(json!(["Gold", "Silver"]))).await?;
    field("vip", "VIP", "checkbox", false, None).await?;
    field("fleet", "Fleet size", "number", false, None).await?;
    for (name, values) in [
        ("Nine", json!({ "tier": "Gold", "vip": true, "fleet": 9 })),
        ("Ten", json!({ "tier": "Silver", "vip": false, "fleet": 10 })),
        ("Eighty", json!({ "tier": "Gold", "vip": false, "fleet": 80 })),
    ] {
        create!(Account {
            name,
            custom_fields: values,
            owner_id: crew.rep.id
        })
        .await?;
    }

    let names = async |query: &str, viewer: &User| {
        let mut names = Vec::new();
        app.get(format!("/accounts?{query}"))
            .acting_as(viewer)
            .await
            .assert_inertia()
            .satisfies("accounts.data", |rows: Vec<Value>| {
                names = rows
                    .iter()
                    .filter_map(|row| row["name"].as_str().map(str::to_owned))
                    .collect();
                true
            });
        names
    };

    assert_eq!(names("cf_tier=Gold&sort=name", &crew.rep).await, ["Eighty", "Nine"]);
    assert_eq!(names("cf_tier=Gold&cf_vip=1", &crew.rep).await, ["Nine"]);
    assert_eq!(names("sort=custom:fleet", &crew.rep).await, ["Nine", "Ten", "Eighty"]);
    assert_eq!(
        names("sort=custom:fleet&direction=desc", &crew.rep).await,
        ["Eighty", "Ten", "Nine"]
    );
    assert_eq!(names("sort=custom:nope&cf_nope=x", &crew.rep).await.len(), 3);
    Ok(())
}
