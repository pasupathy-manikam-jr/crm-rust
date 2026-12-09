mod support;

use app::models::{Team, User};
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_admins_manage_users(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.get("/users").await.assert_redirect_to("/login");
    app.get("/users").acting_as(&crew.manager).await.assert_forbidden();
    app.get("/teams").acting_as(&crew.rep).await.assert_forbidden();
    app.get("/users")
        .acting_as(&crew.admin)
        .await
        .assert_inertia()
        .component("users/index")
        .equals("roles.1", json!({ "value": "sales-manager", "label": "Sales manager" }))
        .equals("teams.0.name", "North");
    app.get(format!("/users?search={}", crew.outsider.email))
        .acting_as(&crew.admin)
        .await
        .assert_inertia()
        .equals("users.total", 1)
        .equals("users.data.0.team", "South")
        .equals("users.data.0.role_label", "Sales rep")
        .equals("filters.search", crew.outsider.email.as_str());
    Ok(())
}

#[laravel::test]
async fn admin_adds_a_user_with_role_and_team(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let team = create!(Team { name: "East" }).await?;

    app.post("/users")
        .acting_as(&crew.admin)
        .form([
            ("name", "Siti Rahman"),
            ("email", "siti@example.com"),
            ("role", "sales-rep"),
            ("team_id", team.id.to_string().as_str()),
            ("password", "Zx123456"),
        ])
        .await
        .assert_redirect_to("/users");

    let user = User::query()
        .filter(User::email.eq("siti@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!((user.role.as_deref(), user.team_id), (Some("sales-rep"), Some(team.id)));
    assert!(user.email_verified_at.is_some());
    assert!(hash::check("Zx123456", &user.password).await);
    Ok(())
}

#[laravel::test]
async fn adding_a_user_requires_name_email_role_and_password(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/users")
        .acting_as(&crew.admin)
        .form([("name", "")])
        .await
        .assert_invalid_messages(&[
            ("name", "The name field is required."),
            ("email", "The email field is required."),
            ("role", "The role field is required."),
            ("password", "The password field is required."),
        ]);
    Ok(())
}

#[laravel::test]
async fn editing_without_a_password_keeps_it_and_no_team_clears_the_team(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.put(format!("/users/{}", crew.rep.id))
        .from("/users")
        .acting_as(&crew.admin)
        .form([
            ("name", "Renamed"),
            ("email", crew.rep.email.as_str()),
            ("role", "sales-manager"),
            ("team_id", "none"),
            ("password", ""),
        ])
        .await
        .assert_redirect_back_without_errors();

    let rep = User::find_or_fail(crew.rep.id).await?;
    assert_eq!(
        (rep.name.as_str(), rep.team_id, rep.role.as_deref()),
        ("Renamed", None, Some("sales-manager"))
    );
    assert!(hash::check("password", &rep.password).await);
    Ok(())
}

#[laravel::test]
async fn admins_cannot_remove_their_own_admin_role(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.put(format!("/users/{}", crew.admin.id))
        .acting_as(&crew.admin)
        .form([
            ("name", crew.admin.name.as_str()),
            ("email", crew.admin.email.as_str()),
            ("role", "sales-rep"),
        ])
        .await
        .assert_invalid_messages(&[("role", "You can't remove your own admin role.")]);

    assert!(User::find_or_fail(crew.admin.id).await?.is_admin());
    Ok(())
}

#[laravel::test]
async fn admins_can_delete_others_but_not_themselves_or_record_owners(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    support::account(&crew.manager, "Teraju").await?;

    app.delete(format!("/users/{}", crew.admin.id))
        .acting_as(&crew.admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.type", "error");
    app.delete(format!("/users/{}", crew.manager.id))
        .acting_as(&crew.admin)
        .await
        .assert_redirect();
    app.delete(format!("/users/{}", crew.rep.id))
        .acting_as(&crew.admin)
        .await
        .assert_redirect();

    assert!(User::find(crew.admin.id).await?.is_some());
    assert!(User::find(crew.manager.id).await?.is_some());
    assert!(User::find(crew.rep.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn deleting_a_team_keeps_its_members_without_a_team(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let team = crew.rep.team_id.expect("a team");

    app.get("/teams")
        .acting_as(&crew.admin)
        .await
        .assert_inertia()
        .component("teams/index")
        .equals("teams.0", json!({ "id": team, "name": "North", "users_count": 2 }));
    app.delete(format!("/teams/{team}"))
        .acting_as(&crew.admin)
        .await
        .assert_redirect();

    assert!(Team::find(team).await?.is_none());
    assert_eq!(User::find_or_fail(crew.rep.id).await?.team_id, None);
    Ok(())
}

#[laravel::test]
async fn team_names_are_unique(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let team = crew.rep.team_id.expect("a team");

    app.post("/teams")
        .acting_as(&crew.admin)
        .form([("name", "North")])
        .await
        .assert_invalid_messages(&[("name", "The name has already been taken.")]);
    app.put(format!("/teams/{team}"))
        .from("/teams")
        .acting_as(&crew.admin)
        .form([("name", "North")])
        .await
        .assert_redirect_back_without_errors();
    Ok(())
}
