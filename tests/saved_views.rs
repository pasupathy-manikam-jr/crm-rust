mod support;

use app::models::{SavedView, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn a_view_saves_only_known_filters_and_is_shared_back_to_its_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/saved-views")
        .acting_as(&user)
        .from("/leads")
        .form([
            ("list", "leads"),
            ("name", "Qualified"),
            ("query[status]", "qualified"),
            ("query[sort]", "company"),
            ("query[page]", "3"),
            ("query[evil]", "x"),
            ("query[search]", ""),
        ])
        .await
        .assert_redirect_back_without_errors();

    let view = SavedView::query().first_or_fail().await?;
    assert_eq!(view.filters, json!({ "status": "qualified", "sort": "company" }));
    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("savedViews.0.name", "Qualified");
    Ok(())
}

#[laravel::test]
async fn saving_the_same_name_replaces_and_unknown_lists_are_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for status in ["new", "lost"] {
        app.post("/saved-views")
            .acting_as(&user)
            .form([("list", "leads"), ("name", "Mine"), ("query[status]", status)])
            .await
            .assert_redirect();
    }
    let views = SavedView::query().get().await?;
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].filters, json!({ "status": "lost" }));

    app.post("/saved-views")
        .acting_as(&user)
        .form([("list", "users"), ("name", "x")])
        .await
        .assert_invalid(&["list"]);
    Ok(())
}

#[laravel::test]
async fn users_cannot_see_or_delete_someone_elses_views(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let view = create!(SavedView {
        user_id: owner.id,
        list: "deals",
        name: "Theirs",
        filters: json!({}),
    })
    .await?;
    let other = User::factory().create().await?;

    app.delete(format!("/saved-views/{}", view.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.get("/dashboard")
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("savedViews", 0);
    app.assert_model_exists(&view).await;

    app.delete(format!("/saved-views/{}", view.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.assert_model_missing(&view).await;
    Ok(())
}
