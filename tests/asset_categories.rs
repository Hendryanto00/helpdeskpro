use app::models::{AssetCategory, Role, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

#[laravel::test]
async fn asset_categories_require_active_administrator_or_asset_manager(app: Application) -> laravel::Result<()> {
    let category = AssetCategory::factory().create().await?;
    for path in [
        "/asset-categories".to_owned(),
        "/asset-categories/create".to_owned(),
        format!("/asset-categories/{}/edit", category.id),
    ] {
        app.get(&path).await.assert_redirect_to("/login");
    }
    app.post("/asset-categories").await.assert_redirect_to("/login");
    app.put(format!("/asset-categories/{}", category.id))
        .await
        .assert_redirect_to("/login");
    for slug in ["requester", "it_support", "supervisor"] {
        let user = user_with_role(slug).await?;
        for path in [
            "/asset-categories".to_owned(),
            "/asset-categories/create".to_owned(),
            format!("/asset-categories/{}/edit", category.id),
        ] {
            app.get(&path).acting_as(&user).await.assert_forbidden();
        }
        app.post("/asset-categories")
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_forbidden();
        app.put(format!("/asset-categories/{}", category.id))
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_forbidden();
        app.get("/dashboard")
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("can_manage_asset_masters", false);
    }
    for slug in ["administrator", "asset_manager"] {
        let mut user = user_with_role(slug).await?;
        update!(user { is_active: false }).await?;
        app.get("/asset-categories")
            .acting_as(&user)
            .await
            .assert_redirect_to("/login");
        app.post("/asset-categories")
            .acting_as(&user)
            .form([("name", "Forbidden")])
            .await
            .assert_redirect_to("/login");
    }
    app.assert_database_count("asset_categories", 1).await;
    app.assert_database_count("activity_logs", 0).await;
    Ok(())
}

#[laravel::test]
async fn asset_managers_and_administrators_create_and_update_categories_with_audit(
    app: Application,
) -> laravel::Result<()> {
    app.freeze_second();
    for slug in ["administrator", "asset_manager"] {
        let actor = user_with_role(slug).await?;
        app.get("/asset-categories/create")
            .acting_as(&actor)
            .await
            .assert_ok()
            .assert_inertia()
            .component("asset_categories/Form")
            .equals("category", json!(null))
            .equals("can_manage_asset_masters", true);
        app.post("/asset-categories")
            .acting_as(&actor)
            .json(json!({"name": slug, "description": "Perangkat kerja", "is_active": true, "id": 99999}))
            .await
            .assert_redirect_to("/asset-categories");
        let category = AssetCategory::query()
            .filter(AssetCategory::name.eq(slug))
            .first()
            .await?
            .unwrap();
        assert_ne!(category.id, 99999);
        app.get(format!("/asset-categories/{}/edit", category.id))
            .acting_as(&actor)
            .await
            .assert_ok()
            .assert_inertia()
            .component("asset_categories/Form")
            .equals("category.name", slug);
        app.put(format!("/asset-categories/{}", category.id))
            .acting_as(&actor)
            .form([("name", slug), ("description", "")])
            .await
            .assert_redirect_to("/asset-categories");
        let inactive = AssetCategory::find_or_fail(category.id).await?;
        assert!(!inactive.is_active);
        assert!(inactive.description.is_none());
        app.assert_database_has(
            "activity_logs",
            json!({"user_id": actor.id, "action": "asset_category.created",
            "subject_type": "asset_category", "subject_id": category.id}),
        )
        .await;
        app.assert_database_has(
            "activity_logs",
            json!({"user_id": actor.id, "action": "asset_category.updated",
            "subject_type": "asset_category", "subject_id": category.id,
            "properties": {"before": category, "after": inactive}}),
        )
        .await;
        app.put(format!("/asset-categories/{}", category.id))
            .acting_as(&actor)
            .form([("name", slug), ("is_active", "1")])
            .await
            .assert_redirect();
        assert!(AssetCategory::find_or_fail(category.id).await?.is_active);
        app.delete(format!("/asset-categories/{}", category.id))
            .acting_as(&actor)
            .await
            .assert_status(405);
    }
    app.assert_database_count("asset_categories", 2).await;
    app.assert_database_count("activity_logs", 6).await;
    Ok(())
}

#[laravel::test]
async fn asset_categories_reject_duplicates_and_invalid_fields_without_partial_audit(
    app: Application,
) -> laravel::Result<()> {
    let actor = user_with_role("asset_manager").await?;
    let category = create!(AssetCategory { name: "Laptop" }).await?;
    let other = create!(AssetCategory { name: "Monitor" }).await?;
    for payload in [
        json!({"name": "Laptop"}),
        json!({"name": "   "}),
        json!({"name": "x".repeat(101), "description": "x".repeat(2001)}),
    ] {
        app.post("/asset-categories")
            .acting_as(&actor)
            .json(payload)
            .await
            .assert_invalid(&["name"]);
    }
    app.put(format!("/asset-categories/{}", other.id))
        .acting_as(&actor)
        .json(json!({"name": category.name, "is_active": true}))
        .await
        .assert_invalid(&["name"]);
    app.put(format!("/asset-categories/{}", category.id))
        .acting_as(&actor)
        .json(json!({"name": "Laptop", "description": "x".repeat(2001), "is_active": true}))
        .await
        .assert_invalid(&["description"]);
    app.assert_database_count("asset_categories", 2).await;
    app.assert_database_count("activity_logs", 0).await;
    assert!(AssetCategory::find_or_fail(category.id).await?.is_active);
    Ok(())
}

#[laravel::test]
async fn asset_category_search_status_and_pagination_keep_filters(app: Application) -> laravel::Result<()> {
    let actor = user_with_role("asset_manager").await?;
    for index in 0..16 {
        create!(AssetCategory {
            name: format!("Perangkat {index:02}")
        })
        .await?;
    }
    create!(AssetCategory {
        name: "Perangkat lama",
        is_active: false
    })
    .await?;
    create!(AssetCategory { name: "Lainnya" }).await?;
    app.get("/asset-categories?search=Perangkat&is_active=true&page=2")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("asset_categories/Index")
        .equals("categories.total", 16)
        .has_count("categories.data", 1)
        .equals("categories.data.0.name", "Perangkat 15")
        .equals("is_active", true)
        .equals("search", "Perangkat")
        .satisfies("categories.links", |links: Vec<serde_json::Value>| {
            links.iter().any(|link| {
                link["url"]
                    .as_str()
                    .is_some_and(|url| url.contains("search=Perangkat") && url.contains("is_active=true"))
            })
        });
    app.get("/asset-categories?is_active=false")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("categories.total", 1);
    app.get("/asset-categories?search=TidakAda")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("categories.data", 0);
    Ok(())
}
