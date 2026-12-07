use app::models::User;
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_view_login_but_not_dashboard(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.post("/logout").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn active_users_can_login_and_logout(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/dashboard").assert_authenticated_as(&user);
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");
    app.get("/login")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/dashboard");
    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/login").assert_guest();
    app.get("/dashboard")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn wrong_password_and_inactive_accounts_cannot_login(app: Application) -> laravel::Result<()> {
    let active = User::factory().create().await?;
    let inactive = User::factory().inactive().create().await?;
    for (email, password) in [
        (active.email.as_str(), "wrong-password"),
        (inactive.email.as_str(), "password"),
        ("missing@example.com", "password"),
    ] {
        app.post("/login")
            .from("/login")
            .form([("email", email), ("password", password)])
            .await
            .assert_redirect_to("/login")
            .assert_invalid(&["email"])
            .assert_guest()
            .assert_session_missing_input("password");
    }
    Ok(())
}

#[laravel::test]
async fn login_requires_valid_input_and_limits_failed_attempts(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("email", "invalid"), ("password", "")])
        .await
        .assert_invalid(&["email", "password"])
        .assert_guest();
    for _ in 0..5 {
        app.post("/login")
            .form([("email", "blocked@example.com"), ("password", "wrong")])
            .await
            .assert_invalid(&["email"]);
    }
    app.post("/login")
        .form([("email", "blocked@example.com"), ("password", "wrong")])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn disabling_an_account_ends_existing_access(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&user);
    update!(user { is_active: false }).await?;
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}
