use app::models::{Asset, AssetCategory, AssetCondition, AssetStatus, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

#[laravel::test]
async fn asset_management_creates_updates_and_records_history(app: Application) -> laravel::Result<()> {
    let actor = user_with_role("asset_manager").await?;
    let category = create!(AssetCategory { name: "Laptop" }).await?;

    app.post("/assets")
        .acting_as(&actor)
        .json(json!({
            "asset_code": "AST-001",
            "name": "Laptop operasional",
            "asset_category_id": category.id,
            "condition": "good",
            "status": "available",
            "purchase_date": null,
            "warranty_until": null,
            "location_id": null,
            "notes": null
        }))
        .await
        .assert_redirect();

    let asset = Asset::query()
        .filter(Asset::asset_code.eq("AST-001"))
        .first()
        .await?
        .unwrap();
    assert_eq!(asset.status, AssetStatus::Available);
    app.assert_database_count("asset_histories", 1).await;

    app.put(format!("/assets/{}", asset.id))
        .acting_as(&actor)
        .json(json!({
            "asset_code": "AST-001",
            "name": "Laptop operasional",
            "asset_category_id": category.id,
            "condition": "damaged",
            "status": "maintenance",
            "purchase_date": null,
            "warranty_until": null,
            "location_id": null,
            "notes": "Perlu pemeriksaan",
            "change_note": "Kondisi berubah"
        }))
        .await
        .assert_redirect_to(format!("/assets/{}", asset.id));

    let updated = Asset::find_or_fail(asset.id).await?;
    assert_eq!(updated.condition, AssetCondition::Damaged);
    assert_eq!(updated.status, AssetStatus::Maintenance);
    assert_eq!(updated.notes.as_deref(), Some("Perlu pemeriksaan"));
    app.assert_database_count("asset_histories", 2).await;
    app.assert_database_has(
        "activity_logs",
        json!({
            "user_id": actor.id,
            "action": "asset.updated",
            "subject_type": "asset",
            "subject_id": asset.id
        }),
    )
    .await;

    app.get(format!("/assets/{}", asset.id))
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("assets/Show")
        .equals("asset.condition", "damaged")
        .equals("asset.status", "maintenance")
        .has_count("histories.data", 2);

    Ok(())
}

#[laravel::test]
async fn asset_search_filters_and_pagination_preserve_query(app: Application) -> laravel::Result<()> {
    let actor = user_with_role("asset_manager").await?;
    let category = create!(AssetCategory { name: "Laptop" }).await?;

    for index in 0..32 {
        create!(Asset {
            asset_code: format!("LAP-{index:02}"),
            name: format!("Laptop {index:02}"),
            asset_category_id: category.id,
            condition: if index % 2 == 0 {
                AssetCondition::Good
            } else {
                AssetCondition::Fair
            }
        })
        .await?;
    }

    app.get("/assets?search=Laptop&condition=good&status=available&sort=code&page=2")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("assets/Index")
        .equals("assets.total", 16)
        .has_count("assets.data", 1)
        .equals("assets.data.0.asset_code", "LAP-30")
        .equals("filters.search", "Laptop")
        .satisfies("assets.links", |links: Vec<serde_json::Value>| {
            links.iter().any(|link| {
                link["url"].as_str().is_some_and(|url| {
                    url.contains("search=Laptop")
                        && url.contains("condition=good")
                        && url.contains("status=available")
                        && url.contains("sort=code")
                })
            })
        });

    Ok(())
}

#[laravel::test]
async fn archived_assets_require_reason_and_are_hidden_from_default_list(app: Application) -> laravel::Result<()> {
    let actor = user_with_role("asset_manager").await?;
    let category = create!(AssetCategory { name: "Laptop" }).await?;
    let asset = create!(Asset {
        asset_code: "AST-ARCHIVE",
        name: "Laptop lama",
        asset_category_id: category.id
    })
    .await?;

    app.post(format!("/assets/{}/archive", asset.id))
        .acting_as(&actor)
        .form([("reason", "")])
        .await
        .assert_invalid(&["reason"]);
    assert_eq!(Asset::find_or_fail(asset.id).await?.status, AssetStatus::Available);
    app.assert_database_count("asset_histories", 0).await;

    app.post(format!("/assets/{}/archive", asset.id))
        .acting_as(&actor)
        .form([("reason", "Aset sudah tidak digunakan")])
        .await
        .assert_redirect_to(format!("/assets/{}", asset.id));

    let archived = Asset::find_or_fail(asset.id).await?;
    assert_eq!(archived.status, AssetStatus::Archived);
    app.assert_database_count("asset_histories", 1).await;
    app.assert_database_has(
        "asset_histories",
        json!({
            "asset_id": asset.id,
            "changed_by": actor.id,
            "event_type": "archived",
            "notes": "Aset sudah tidak digunakan"
        }),
    )
    .await;
    app.get("/assets")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("assets.total", 0);
    app.get("/assets?status=archived")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("assets.total", 1)
        .equals("assets.data.0.status", "archived");

    Ok(())
}

#[laravel::test]
async fn assets_require_authorized_users_and_assigned_assets_cannot_be_archived(
    app: Application,
) -> laravel::Result<()> {
    let category = create!(AssetCategory { name: "Laptop" }).await?;
    let asset = create!(Asset {
        asset_code: "AST-ASSIGNED",
        name: "Laptop assigned",
        asset_category_id: category.id,
        status: AssetStatus::Assigned
    })
    .await?;

    app.get("/assets").await.assert_redirect_to("/login");
    app.post("/assets").await.assert_redirect_to("/login");

    let requester = user_with_role("requester").await?;
    app.get("/assets").acting_as(&requester).await.assert_forbidden();
    app.post(format!("/assets/{}/archive", asset.id))
        .acting_as(&requester)
        .form([("reason", "Tidak berwenang")])
        .await
        .assert_forbidden();

    let manager = user_with_role("asset_manager").await?;
    app.post(format!("/assets/{}/archive", asset.id))
        .acting_as(&manager)
        .form([("reason", "Masih ditugaskan")])
        .await
        .assert_invalid(&["reason"]);
    assert_eq!(Asset::find_or_fail(asset.id).await?.status, AssetStatus::Assigned);
    app.assert_database_count("asset_histories", 0).await;

    Ok(())
}
