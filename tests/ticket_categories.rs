use app::models::{Role, TicketCategory, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn administrator() -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query()
        .filter(Role::slug.eq("administrator"))
        .first()
        .await?
        .unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

#[laravel::test]
async fn ticket_categories_require_an_active_administrator(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = TicketCategory::factory().create().await?;
    for path in [
        "/ticket-categories".to_owned(),
        "/ticket-categories/create".to_owned(),
        format!("/ticket-categories/{}/edit", category.id),
    ] {
        app.get(&path).await.assert_redirect_to("/login");
        app.get(&path).acting_as(&user).await.assert_forbidden();
    }
    app.post("/ticket-categories")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.put(format!("/ticket-categories/{}", category.id))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_forbidden();
    let mut inactive = administrator().await?;
    laravel::model::update!(inactive { is_active: false }).await?;
    app.get("/ticket-categories")
        .acting_as(&inactive)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn administrators_can_create_categories_with_audit(app: Application) -> laravel::Result<()> {
    let admin = administrator().await?;
    app.get("/ticket-categories/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ticket_categories/Create");
    app.post("/ticket-categories")
        .acting_as(&admin)
        .form([
            ("name", "Hardware"),
            ("description", "Masalah perangkat keras"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect_to("/ticket-categories");
    let category = TicketCategory::query()
        .filter(TicketCategory::name.eq("Hardware"))
        .first()
        .await?
        .unwrap();
    assert!(category.is_active);
    assert_eq!(category.description.as_deref(), Some("Masalah perangkat keras"));
    app.assert_database_has("activity_logs", json!({"user_id": admin.id, "subject_type": "ticket_category", "subject_id": category.id, "action": "ticket_category.created"})).await;
    Ok(())
}

#[laravel::test]
async fn category_forms_reject_duplicates_and_invalid_lengths(app: Application) -> laravel::Result<()> {
    let admin = administrator().await?;
    let category = create!(TicketCategory { name: "Hardware" }).await?;
    let other = create!(TicketCategory { name: "Jaringan" }).await?;
    app.post("/ticket-categories")
        .acting_as(&admin)
        .json(json!({"name": "Hardware", "description": null, "is_active": true}))
        .await
        .assert_invalid(&["name"]);
    app.post("/ticket-categories")
        .acting_as(&admin)
        .json(json!({"name": " ", "description": null, "is_active": true}))
        .await
        .assert_invalid(&["name"]);
    app.post("/ticket-categories")
        .acting_as(&admin)
        .json(json!({"name": "x".repeat(101), "description": "x".repeat(2001), "is_active": true}))
        .await
        .assert_invalid(&["name", "description"]);
    app.put(format!("/ticket-categories/{}", other.id))
        .acting_as(&admin)
        .json(json!({"name": category.name, "description": null, "is_active": true}))
        .await
        .assert_invalid(&["name"]);
    app.assert_database_count("ticket_categories", 2).await;
    app.assert_database_count("activity_logs", 0).await;
    Ok(())
}

#[laravel::test]
async fn categories_can_be_edited_deactivated_and_reactivated_without_deletion(
    app: Application,
) -> laravel::Result<()> {
    let admin = administrator().await?;
    let category = create!(TicketCategory {
        name: "Hardware",
        description: "Deskripsi lama"
    })
    .await?;
    app.get(format!("/ticket-categories/{}/edit", category.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ticket_categories/Edit")
        .equals("category.name", "Hardware");
    app.put(format!("/ticket-categories/{}", category.id))
        .acting_as(&admin)
        .form([("name", "Hardware"), ("description", "")])
        .await
        .assert_redirect_to("/ticket-categories");
    let updated = TicketCategory::find_or_fail(category.id).await?;
    assert!(!updated.is_active);
    assert!(updated.description.is_none());
    app.put(format!("/ticket-categories/{}", category.id))
        .acting_as(&admin)
        .form([
            ("name", "Perangkat keras"),
            ("description", "Deskripsi baru"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect_to("/ticket-categories");
    app.assert_database_has(
        "ticket_categories",
        json!({"id": category.id, "name": "Perangkat keras", "is_active": true}),
    )
    .await;
    app.assert_database_count("ticket_categories", 1).await;
    app.assert_database_has(
        "activity_logs",
        json!({"user_id": admin.id, "subject_id": category.id, "action": "ticket_category.updated"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn category_search_status_filter_and_pagination_preserve_filters(app: Application) -> laravel::Result<()> {
    let admin = administrator().await?;
    for index in 0..16 {
        create!(TicketCategory {
            name: format!("Jaringan {index:02}")
        })
        .await?;
    }
    create!(TicketCategory {
        name: "Jaringan lama",
        is_active: false
    })
    .await?;
    create!(TicketCategory { name: "Hardware" }).await?;
    app.get("/ticket-categories?search=Jaringan&is_active=true&page=2")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ticket_categories/Index")
        .equals("categories.total", 16)
        .has_count("categories.data", 1)
        .equals("search", "Jaringan")
        .equals("is_active", true)
        .satisfies("categories.links", |links: Vec<serde_json::Value>| {
            links.iter().any(|link| {
                link["url"]
                    .as_str()
                    .is_some_and(|url| url.contains("search=Jaringan") && url.contains("is_active=true"))
            })
        });
    app.get("/ticket-categories?is_active=false")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("categories.total", 1)
        .equals("categories.data.0.name", "Jaringan lama");
    app.get("/ticket-categories?search=TidakAda")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("categories.data", 0);
    Ok(())
}
