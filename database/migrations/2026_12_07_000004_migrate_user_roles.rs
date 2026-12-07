use laravel::db::{self, AnyTransaction};

pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for (slug, name) in [
        ("administrator", "Administrator"),
        ("requester", "Requester / Employee"),
        ("it_support", "IT Support / Technician"),
        ("supervisor", "Supervisor / IT Manager"),
        ("asset_manager", "Asset Manager"),
    ] {
        db::query!("INSERT INTO roles (slug, name) VALUES ({slug}, {name})").insert().await?;
    }

    let unknown = db::query!(
        "SELECT COUNT(*) FROM users u WHERE JSON_LENGTH(u.roles) !=
        (SELECT COUNT(*) FROM roles r WHERE JSON_CONTAINS(u.roles, JSON_QUOTE(r.slug)))"
    ).scalar::<i64>().await?.unwrap_or(0);
    if unknown > 0 {
        return Err(laravel::Error::msg("Ada role lama yang tidak dikenali. Sesuaikan mapping sebelum melanjutkan migrasi."));
    }

    db::query!("INSERT INTO role_user (role_id, user_id)
        SELECT r.id, u.id FROM users u JOIN roles r ON JSON_CONTAINS(u.roles, JSON_QUOTE(r.slug))")
        .insert().await?;
    Ok(())
}
