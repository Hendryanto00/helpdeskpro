use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_command_creates_an_active_administrator(app: Application) -> laravel::Result<()> {
    app.command("admin:create")
        .expects_question("Nama administrator", "Admin TI")
        .expects_question("Email administrator", "ADMIN@example.com")
        .expects_password("Password (minimal 12 karakter)", "secure-admin-password")
        .await
        .assert_successful();

    let admin = User::query()
        .filter(User::email.eq("admin@example.com"))
        .first()
        .await?
        .unwrap();
    assert!(admin.is_active);
    assert!(admin.roles.0.contains(&"administrator".to_owned()));
    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "secure-admin-password")])
        .await
        .assert_authenticated_as(&admin);
    Ok(())
}

#[laravel::test]
async fn admin_command_rejects_short_passwords(app: Application) {
    app.command("admin:create")
        .expects_question("Nama administrator", "Admin TI")
        .expects_question("Email administrator", "admin@example.com")
        .expects_password("Password (minimal 12 karakter)", "short")
        .await
        .assert_failed();
    app.assert_database_count("users", 0).await;
}
