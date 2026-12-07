use app::models::{Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_administrators_can_manage_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/users").await.assert_redirect_to("/login");
    app.get("/users").acting_as(&user).await.assert_forbidden();
    app.get("/users/create").acting_as(&user).await.assert_forbidden();
    app.get(format!("/users/{}/edit", user.id))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.post("/users")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.put(format!("/users/{}", user.id))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn administrators_can_create_and_update_users_with_multiple_roles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let admin_role = Role::query()
        .filter(Role::slug.eq("administrator"))
        .first()
        .await?
        .unwrap();
    admin.roles().attach(&admin_role).await?;
    let roles = Role::query()
        .filter(Role::slug.is_in(["requester", "asset_manager"]))
        .get()
        .await?;
    let role_ids: Vec<u64> = roles.iter().map(|role| role.id).collect();
    app.post("/users")
        .acting_as(&admin)
        .json(json!({
            "name": "Staff TI", "email": "STAFF@example.com", "password": "secure-staff-password",
            "is_active": true, "role_ids": role_ids
        }))
        .await
        .assert_redirect_to("/users");
    let user = User::query()
        .filter(User::email.eq("staff@example.com"))
        .first()
        .await?
        .unwrap();
    assert_eq!(user.roles().count().await?, 2);
    app.get("/users?search=staff@example.com")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index");
    app.get(format!("/users/{}/edit", user.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Edit");
    app.put(format!("/users/{}", user.id))
        .acting_as(&admin)
        .json(json!({
            "name": "Staff Baru", "email": "staffbaru@example.com", "is_active": false, "role_ids": [role_ids[0]]
        }))
        .await
        .assert_redirect_to("/users");
    app.assert_database_has(
        "users",
        json!({"id": user.id, "email": "staffbaru@example.com", "is_active": false}),
    )
    .await;
    assert_eq!(user.roles().count().await?, 1);
    app.assert_database_has(
        "activity_logs",
        json!({"user_id": admin.id, "subject_id": user.id, "action": "user.updated"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn administrators_cannot_disable_or_demote_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let role = Role::query()
        .filter(Role::slug.eq("administrator"))
        .first()
        .await?
        .unwrap();
    let requester = Role::query().filter(Role::slug.eq("requester")).first().await?.unwrap();
    admin.roles().attach(&role).await?;
    for (is_active, role_ids) in [(false, vec![role.id]), (true, vec![requester.id])] {
        app.put(format!("/users/{}", admin.id))
            .acting_as(&admin)
            .json(json!({
                "name": admin.name, "email": admin.email, "is_active": is_active, "role_ids": role_ids
            }))
            .await
            .assert_invalid(&["role_ids"]);
    }
    assert!(User::find_or_fail(admin.id).await?.is_active);
    assert!(admin.is_administrator().await?);
    Ok(())
}

#[laravel::test]
async fn user_forms_reject_duplicate_email_invalid_roles_and_short_password(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let role = Role::query()
        .filter(Role::slug.eq("administrator"))
        .first()
        .await?
        .unwrap();
    admin.roles().attach(&role).await?;
    app.post("/users")
        .acting_as(&admin)
        .json(json!({
            "name": "Duplicate", "email": admin.email, "password": "short", "is_active": true, "role_ids": []
        }))
        .await
        .assert_invalid(&["email", "password", "role_ids"]);
    app.post("/users")
        .acting_as(&admin)
        .json(json!({
            "name": "Invalid role", "email": "invalid-role@example.com", "password": "secure-staff-password",
            "is_active": true, "role_ids": [u64::MAX]
        }))
        .await
        .assert_invalid(&["role_ids.0"]);
    let other = User::factory().create().await?;
    app.put(format!("/users/{}", other.id))
        .acting_as(&admin)
        .json(json!({
            "name": other.name, "email": admin.email, "is_active": true, "role_ids": [role.id]
        }))
        .await
        .assert_invalid(&["email"]);
    app.assert_database_missing("users", json!({"email": "invalid-role@example.com"}))
        .await;
    Ok(())
}
