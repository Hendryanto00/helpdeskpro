use laravel::console::{Console, command};
use laravel::hash::Password;
use laravel::model::create;
use laravel::validation::Validate;

use crate::models::User;

#[derive(Validate)]
struct NewAdmin {
    #[validate(required, max_length(150))]
    name: String,
    #[validate(required, email, max_length(190), unique(User::email))]
    email: String,
    #[validate(required, min_length(12))]
    password: Password,
}

/// Create an administrator using a hidden password prompt.
#[command("admin:create")]
async fn create_admin(console: &mut Console) -> laravel::Result<()> {
    let name = console.ask("Nama administrator").required(true).await?;
    let email = console.ask("Email administrator").required(true).await?;
    let password = console
        .password("Password (minimal 12 karakter)")
        .required(true)
        .await?;
    let admin = NewAdmin {
        name: name.trim().to_owned(),
        email: email.trim().to_lowercase(),
        password: password.try_into()?,
    };
    admin.validate().await?;

    create!(User {
        name: admin.name,
        email: admin.email,
        password: admin.password,
        roles: laravel::db::Json(vec!["administrator".to_owned()]),
    })
    .await?;

    console.success("Akun administrator berhasil dibuat.");
    Ok(())
}
