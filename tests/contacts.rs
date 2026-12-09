mod support;

use app::models::Contact;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/contacts").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_contact_can_only_be_linked_to_a_visible_account(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let hidden = support::account(&crew.outsider, "Hidden").await?;
    let owner = crew.rep.id.to_string();

    app.post("/contacts")
        .acting_as(&crew.rep)
        .form([
            ("first_name", "Aina"),
            ("last_name", "Zakaria"),
            ("account_id", hidden.id.to_string().as_str()),
            ("owner_id", &owner),
        ])
        .await
        .assert_invalid_messages(&[("account_id", "Choose one of your accounts.")]);

    app.post("/contacts")
        .acting_as(&crew.rep)
        .await
        .assert_invalid(&["first_name", "last_name", "owner_id"]);
    Ok(())
}

#[laravel::test]
async fn adding_a_contact_with_no_account_chosen_saves_it(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let owner = crew.rep.id.to_string();

    app.post("/contacts")
        .acting_as(&crew.rep)
        .form([
            ("first_name", "Aina"),
            ("last_name", "Zakaria"),
            ("account_id", "none"),
            ("owner_id", &owner),
        ])
        .await
        .assert_redirect();

    let contact = Contact::query()
        .filter(Contact::last_name.eq("Zakaria"))
        .first_or_fail()
        .await?;
    assert_eq!(contact.account_id, None);
    assert_eq!(contact.full_name, "Aina Zakaria");
    Ok(())
}

#[laravel::test]
async fn a_manager_lists_the_teams_contacts_with_their_accounts(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Acme").await?;
    support::contact(&crew.rep, "Zakaria", Some(account.id)).await?;
    support::contact(&crew.outsider, "Lim", None).await?;

    app.get("/contacts")
        .acting_as(&crew.manager)
        .await
        .assert_inertia()
        .component("contacts/index")
        .has_count("contacts.data", 1)
        .equals("contacts.data.0.account.name", "Acme")
        .has_count("accounts", 1);
    Ok(())
}

#[laravel::test]
async fn the_contact_page_and_delete(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let contact = support::contact(&crew.rep, "Zakaria", None).await?;

    app.get(format!("/contacts/{}", contact.id))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("contacts/show")
        .equals("contact.last_name", "Zakaria");

    app.delete(format!("/contacts/{}", contact.id))
        .acting_as(&crew.outsider)
        .await
        .assert_not_found();
    app.delete(format!("/contacts/{}", contact.id))
        .acting_as(&crew.rep)
        .await
        .assert_redirect_to("/contacts");
    assert!(Contact::find_or_fail(contact.id).await?.deleted_at.is_some());
    app.get(format!("/contacts/{}", contact.id))
        .acting_as(&crew.rep)
        .await
        .assert_not_found();
    Ok(())
}
