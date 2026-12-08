use app::models::{Asset, AssetAssignment, AssetCategory, AssetStatus, Role, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

#[laravel::test]
async fn managers_assign_reassign_and_return_assets_atomically(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let manager = user_with_role("asset_manager").await?;
    let first_user = User::factory().create().await?;
    let second_user = User::factory().create().await?;
    let category = AssetCategory::factory().create().await?;
    let asset = create!(Asset {
        asset_code: "AST-OWNER-001",
        name: "Laptop kerja",
        asset_category_id: category.id
    })
    .await?;

    app.post(format!("/assets/{}/assignments", asset.id))
        .acting_as(&manager)
        .json(json!({
            "user_id": first_user.id,
            "effective_date": "2000-01-15",
            "notes": "Penugasan awal"
        }))
        .await
        .assert_redirect_to(format!("/assets/{}", asset.id));
    assert_eq!(Asset::find_or_fail(asset.id).await?.status, AssetStatus::Assigned);
    app.assert_database_has(
        "asset_assignments",
        json!({
            "asset_id": asset.id,
            "user_id": first_user.id,
            "assigned_by": manager.id,
            "returned_at": null,
            "notes": "Penugasan awal"
        }),
    )
    .await;
    let assignment = AssetAssignment::query()
        .filter(AssetAssignment::asset_id.eq(asset.id))
        .first()
        .await?
        .unwrap();
    let expected_effective_date: Timestamp = "2000-01-15T00:00:00Z".parse()?;
    assert_eq!(assignment.assigned_at, expected_effective_date);
    app.assert_database_has(
        "asset_histories",
        json!({"asset_id": asset.id, "changed_by": manager.id, "event_type": "assigned"}),
    )
    .await;
    app.assert_database_has(
        "activity_logs",
        json!({"user_id": manager.id, "action": "asset.assigned", "subject_id": asset.id}),
    )
    .await;
    app.post(format!("/assets/{}/assignments", asset.id))
        .acting_as(&manager)
        .json(json!({
            "user_id": first_user.id,
            "effective_date": "2000-01-15"
        }))
        .await
        .assert_invalid(&["user_id"]);
    app.assert_database_count("asset_assignments", 1).await;

    app.get(format!("/assets/{}", asset.id))
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("current_assignment.user_name", &first_user.name)
        .has_count("assignment_histories.data", 1);
    app.get(format!("/assets?assigned_to={}", first_user.id))
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("assets.total", 1)
        .equals("assets.data.0.active_assignments.0.user.name", &first_user.name)
        .equals("filters.assigned_to", first_user.id);

    app.post(format!("/assets/{}/assignments", asset.id))
        .acting_as(&manager)
        .json(json!({
            "user_id": second_user.id,
            "effective_date": "2000-02-01",
            "notes": "Perpindahan pengguna"
        }))
        .await
        .assert_redirect_to(format!("/assets/{}", asset.id));
    let old_assignment = AssetAssignment::query()
        .filter(AssetAssignment::asset_id.eq(asset.id))
        .filter(AssetAssignment::user_id.eq(first_user.id))
        .first()
        .await?
        .unwrap();
    assert!(old_assignment.returned_at.is_some());
    app.assert_database_has(
        "asset_assignments",
        json!({"asset_id": asset.id, "user_id": second_user.id, "returned_at": null}),
    )
    .await;
    app.assert_database_has(
        "asset_histories",
        json!({"asset_id": asset.id, "changed_by": manager.id, "event_type": "reassigned"}),
    )
    .await;

    app.post(format!("/assets/{}/returns", asset.id))
        .acting_as(&manager)
        .json(json!({"notes": "Perangkat diterima kembali"}))
        .await
        .assert_redirect_to(format!("/assets/{}", asset.id));
    assert_eq!(Asset::find_or_fail(asset.id).await?.status, AssetStatus::Available);
    let active_assignments = AssetAssignment::query()
        .filter(AssetAssignment::asset_id.eq(asset.id))
        .filter(AssetAssignment::returned_at.is_null())
        .count()
        .await?;
    assert_eq!(active_assignments, 0);
    app.assert_database_has(
        "asset_histories",
        json!({"asset_id": asset.id, "changed_by": manager.id, "event_type": "returned",
        "notes": "Perangkat diterima kembali"}),
    )
    .await;
    app.assert_database_count("asset_assignments", 2).await;
    app.assert_database_count("asset_histories", 3).await;

    Ok(())
}

#[laravel::test]
async fn assignment_routes_require_asset_managers_and_active_users(app: Application) -> laravel::Result<()> {
    let category = AssetCategory::factory().create().await?;
    let asset = create!(Asset {
        asset_code: "AST-OWNER-002",
        name: "Laptop",
        asset_category_id: category.id
    })
    .await?;
    app.post(format!("/assets/{}/assignments", asset.id))
        .json(json!({}))
        .await
        .assert_unauthorized();

    let requester = user_with_role("requester").await?;
    app.post(format!("/assets/{}/assignments", asset.id))
        .acting_as(&requester)
        .json(json!({"user_id": requester.id, "effective_date": "2000-01-15"}))
        .await
        .assert_forbidden();
    app.post(format!("/assets/{}/returns", asset.id))
        .acting_as(&requester)
        .json(json!({}))
        .await
        .assert_forbidden();

    let manager = user_with_role("administrator").await?;
    let mut inactive_user = User::factory().create().await?;
    update!(inactive_user { is_active: false }).await?;
    app.post(format!("/assets/{}/assignments", asset.id))
        .acting_as(&manager)
        .json(json!({"user_id": inactive_user.id, "effective_date": "2000-01-15"}))
        .await
        .assert_invalid(&["user_id"]);
    let active_user = User::factory().create().await?;
    app.post(format!("/assets/{}/assignments", asset.id))
        .acting_as(&manager)
        .json(json!({"user_id": active_user.id, "effective_date": "9999-12-31"}))
        .await
        .assert_invalid(&["effective_date"]);
    app.post(format!("/assets/{}/assignments", asset.id))
        .acting_as(&manager)
        .json(json!({"user_id": active_user.id}))
        .await
        .assert_invalid(&["effective_date"]);
    app.post(format!("/assets/{}/returns", asset.id))
        .acting_as(&manager)
        .json(json!({}))
        .await
        .assert_status(409);
    assert_eq!(Asset::find_or_fail(asset.id).await?.status, AssetStatus::Available);
    app.assert_database_count("asset_assignments", 0).await;
    app.assert_database_count("asset_histories", 0).await;

    Ok(())
}
