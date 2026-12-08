use app::models::{Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_is_a_public_landing_page(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("auth_user", json!(null))
        .missing("laravelVersion");
}

#[laravel::test]
async fn signed_in_users_receive_only_their_name_id_and_roles_for_navigation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let role = Role::query()
        .filter(Role::slug.eq("asset_manager"))
        .first()
        .await?
        .unwrap();
    user.roles().attach(&role).await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("auth_user.id", user.id)
        .equals("auth_user.name", &user.name)
        .equals("auth_user.roles", json!(["asset_manager"]))
        .missing("auth_user.password")
        .missing("auth_user.email")
        .missing("auth_user.remember_token")
        .equals("can_manage_asset_masters", true)
        .equals("can_view_ticket_queue", false);
    Ok(())
}

#[laravel::test]
async fn the_role_guide_requires_an_active_account_and_supports_multiple_roles(
    app: Application,
) -> laravel::Result<()> {
    app.get("/guide").await.assert_redirect_to("/login");
    let user = User::factory().create().await?;
    app.get("/guide")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Guide")
        .equals("auth_user.roles", json!(["requester"]));
    for slug in ["supervisor", "asset_manager"] {
        let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
        user.roles().attach(&role).await?;
    }
    app.get("/guide")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("auth_user.roles", 2)
        .equals("can_view_ticket_queue", true)
        .equals("can_manage_asset_masters", true)
        .equals("can_manage_users", false);
    let inactive = User::factory().inactive().create().await?;
    app.get("/guide")
        .acting_as(&inactive)
        .await
        .assert_redirect_to("/login");
    Ok(())
}
