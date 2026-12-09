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

#[laravel::test]
async fn admins_add_fields_with_a_generated_key_and_others_cannot(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/custom-fields")
        .from("/custom-fields")
        .acting_as(&crew.admin)
        .form([("entity", "account"), ("label", "Fleet size"), ("type", "number")])
        .await
        .assert_redirect_back_without_errors();
    app.post("/custom-fields")
        .from("/custom-fields")
        .acting_as(&crew.admin)
        .form([("entity", "account"), ("label", "Fleet size"), ("type", "text")])
        .await
        .assert_redirect_back_without_errors();

    let fields = FieldDefinition::query().order_by(FieldDefinition::id).get().await?;
    let keys: Vec<&str> = fields.iter().map(|field| field.key.as_str()).collect();
    assert_eq!(keys, ["fleet_size", "fleet_size_2"]);
    assert_eq!((fields[0].position, fields[1].position), (1, 2));
    assert!(fields[0].active && !fields[0].required);
    app.post("/custom-fields")
        .acting_as(&crew.manager)
        .form([("entity", "account"), ("label", "X"), ("type", "text")])
        .await
        .assert_forbidden();
    app.get("/custom-fields").acting_as(&crew.rep).await.assert_forbidden();
    app.get("/custom-fields")
        .acting_as(&crew.admin)
        .await
        .assert_inertia()
        .component("custom-fields/index")
        .equals("fields.1.key", "fleet_size_2")
        .equals("types.5", json!({ "value": "select", "label": "Dropdown" }));
    Ok(())
}

#[laravel::test]
async fn dropdowns_need_choices_and_the_type_cannot_change_later(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/custom-fields")
        .acting_as(&crew.admin)
        .form([
            ("entity", "lead"),
            ("label", "Region"),
            ("type", "select"),
            ("options", ""),
        ])
        .await
        .assert_invalid_messages(&[("options", "List at least one choice, one per line.")]);
    app.post("/custom-fields")
        .acting_as(&crew.admin)
        .form([
            ("entity", "lead"),
            ("label", "Region"),
            ("type", "text"),
            ("options", "North"),
        ])
        .await
        .assert_invalid_messages(&[("options", "Only dropdown fields have choices.")]);

    let field = field("region", "Region", "select", false, Some(json!(["North"]))).await?;
    app.put(format!("/custom-fields/{}", field.id))
        .acting_as(&crew.admin)
        .form([("label", "Region"), ("type", "text"), ("options", "North\nSouth")])
        .await
        .assert_invalid(&["type"]);
    app.put(format!("/custom-fields/{}", field.id))
        .from("/custom-fields")
        .acting_as(&crew.admin)
        .form([
            ("label", "Area"),
            ("options", " North\r\nSouth\n\nNorth"),
            ("required", "yes"),
            ("active", "inactive"),
        ])
        .await
        .assert_redirect_back_without_errors();
    let field = FieldDefinition::find_or_fail(field.id).await?;
    assert_eq!(
        (field.label.as_str(), field.options, field.required, field.active),
        ("Area", Some(json!(["North", "South"])), true, false)
    );
    Ok(())
}

#[laravel::test]
async fn deleting_a_field_removes_it_and_its_values_but_only_admins_may(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let vip = field("vip", "VIP", "checkbox", false, None).await?;
    field("tier", "Tier", "text", false, None).await?;
    let account = create!(Account {
        name: "Teraju",
        custom_fields: json!({ "vip": true, "tier": "Gold" }),
        owner_id: crew.rep.id
    })
    .await?;

    app.delete(format!("/custom-fields/{}", vip.id))
        .acting_as(&crew.rep)
        .await
        .assert_forbidden();
    app.delete(format!("/custom-fields/{}", vip.id))
        .acting_as(&crew.admin)
        .await
        .assert_redirect();

    assert!(FieldDefinition::find(vip.id).await?.is_none());
    assert_eq!(
        Account::find_or_fail(account.id).await?.custom_fields,
        Some(json!({ "tier": "Gold" }))
    );
    Ok(())
}
