use app::models::{Location, Role, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = Role::query().filter(Role::slug.eq(slug)).first().await?.unwrap();
    user.roles().attach(&role).await?;
    Ok(user)
}

#[laravel::test]
async fn locations_require_active_asset_management_permissions(app: Application) -> laravel::Result<()> {
    let location = Location::factory().create().await?;
    for path in [
        "/locations".to_owned(),
        "/locations/create".to_owned(),
        format!("/locations/{}/edit", location.id),
    ] {
        app.get(&path).await.assert_redirect_to("/login");
    }
    app.post("/locations").await.assert_redirect_to("/login");
    app.put(format!("/locations/{}", location.id))
        .await
        .assert_redirect_to("/login");
    for slug in ["requester", "it_support", "supervisor"] {
        let user = user_with_role(slug).await?;
        for path in [
            "/locations".to_owned(),
            "/locations/create".to_owned(),
            format!("/locations/{}/edit", location.id),
        ] {
            app.get(&path).acting_as(&user).await.assert_forbidden();
        }
        app.post("/locations")
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_forbidden();
        app.put(format!("/locations/{}", location.id))
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_forbidden();
    }
    let mut inactive = user_with_role("asset_manager").await?;
    update!(inactive { is_active: false }).await?;
    app.get("/locations")
        .acting_as(&inactive)
        .await
        .assert_redirect_to("/login");
    app.put(format!("/locations/{}", location.id))
        .acting_as(&inactive)
        .form([("name", "Tidak boleh")])
        .await
        .assert_redirect_to("/login");
    app.assert_database_count("locations", 1).await;
    app.assert_database_count("activity_logs", 0).await;
    Ok(())
}

#[laravel::test]
async fn asset_managers_and_administrators_create_nested_locations_with_audit(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let admin = user_with_role("administrator").await?;
    let manager = user_with_role("asset_manager").await?;
    app.get("/locations/create")
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia()
        .component("locations/Form")
        .equals("location", json!(null))
        .has_count("parents", 0);
    app.post("/locations")
        .acting_as(&admin)
        .form([("name", "Gedung A"), ("is_active", "1")])
        .await
        .assert_redirect_to("/locations");
    let root = Location::query()
        .filter(Location::name.eq("Gedung A"))
        .first()
        .await?
        .unwrap();
    app.post("/locations")
        .acting_as(&manager)
        .json(json!({"name": "Lantai 1", "parent_id": root.id, "description": "Operasional", "is_active": true}))
        .await
        .assert_redirect_to("/locations");
    let child = Location::query()
        .filter(Location::name.eq("Lantai 1"))
        .first()
        .await?
        .unwrap();
    assert_eq!(child.parent_id, Some(root.id));
    app.assert_database_has(
        "activity_logs",
        json!({"user_id": manager.id, "subject_type": "location",
        "subject_id": child.id, "action": "location.created", "properties": {"before": null, "after": child}}),
    )
    .await;
    app.get("/locations/create")
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("parents", |parents: Vec<serde_json::Value>| {
            parents.iter().any(|parent| parent["label"] == "Gedung A / Lantai 1")
        });
    app.get(format!("/locations?parent_id={}", root.id))
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("locations.data.0.parent.name", "Gedung A");
    app.assert_database_count("locations", 2).await;
    app.assert_database_count("activity_logs", 2).await;
    Ok(())
}

#[laravel::test]
async fn location_forms_reject_invalid_parents_and_cycles_without_changes(app: Application) -> laravel::Result<()> {
    let actor = user_with_role("asset_manager").await?;
    let root = create!(Location { name: "Gedung" }).await?;
    let child = create!(Location {
        name: "Lantai",
        parent_id: Some(root.id)
    })
    .await?;
    let grandchild = create!(Location {
        name: "Ruangan",
        parent_id: Some(child.id)
    })
    .await?;
    for parent_id in [root.id, child.id, grandchild.id] {
        app.put(format!("/locations/{}", root.id))
            .acting_as(&actor)
            .json(json!({"name": "Gedung", "parent_id": parent_id, "is_active": true}))
            .await
            .assert_invalid(&["parent_id"]);
    }
    app.post("/locations")
        .acting_as(&actor)
        .json(json!({"name": "Baru", "parent_id": 999999, "is_active": true}))
        .await
        .assert_invalid(&["parent_id"]);
    app.put(format!("/locations/{}", child.id))
        .acting_as(&actor)
        .json(json!({"name": "Lantai", "parent_id": 999999, "is_active": true}))
        .await
        .assert_invalid(&["parent_id"]);
    app.post("/locations")
        .acting_as(&actor)
        .json(json!({"name": " ", "is_active": true}))
        .await
        .assert_invalid(&["name"]);
    app.post("/locations")
        .acting_as(&actor)
        .json(json!({"name": "x".repeat(101), "description": "x".repeat(2001), "is_active": true}))
        .await
        .assert_invalid(&["name", "description"]);
    assert!(Location::find_or_fail(root.id).await?.parent_id.is_none());
    assert_eq!(Location::find_or_fail(child.id).await?.parent_id, Some(root.id));
    app.assert_database_count("locations", 3).await;
    app.assert_database_count("activity_logs", 0).await;
    Ok(())
}

#[laravel::test]
async fn location_deactivation_and_reparenting_keep_active_ancestors(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let actor = user_with_role("asset_manager").await?;
    let root = create!(Location { name: "Gedung A" }).await?;
    let floor = create!(Location {
        name: "Lantai 1",
        parent_id: Some(root.id)
    })
    .await?;
    let room = create!(Location {
        name: "Ruangan",
        parent_id: Some(floor.id)
    })
    .await?;
    let other = create!(Location { name: "Gedung B" }).await?;
    for location in [&root, &floor] {
        app.put(format!("/locations/{}", location.id))
            .acting_as(&actor)
            .json(json!({"name": location.name, "parent_id": location.parent_id, "is_active": false}))
            .await
            .assert_invalid(&["is_active"]);
    }
    app.assert_database_count("activity_logs", 0).await;
    for location in [&room, &floor, &root] {
        app.put(format!("/locations/{}", location.id))
            .acting_as(&actor)
            .json(json!({"name": location.name, "parent_id": location.parent_id, "is_active": false}))
            .await
            .assert_redirect_to("/locations");
    }
    app.post("/locations")
        .acting_as(&actor)
        .json(json!({"name": "Baru", "parent_id": root.id, "is_active": true}))
        .await
        .assert_invalid(&["parent_id"]);
    app.put(format!("/locations/{}", room.id))
        .acting_as(&actor)
        .json(json!({"name": room.name, "parent_id": floor.id, "is_active": true}))
        .await
        .assert_invalid(&["parent_id"]);
    let before = Location::find_or_fail(room.id).await?;
    app.put(format!("/locations/{}", room.id))
        .acting_as(&actor)
        .json(json!({"name": "Ruangan pindah", "parent_id": other.id, "is_active": true}))
        .await
        .assert_redirect();
    let moved = Location::find_or_fail(room.id).await?;
    assert_eq!(moved.parent_id, Some(other.id));
    assert!(moved.is_active);
    app.assert_database_has(
        "activity_logs",
        json!({"user_id": actor.id, "action": "location.updated",
        "subject_type": "location", "subject_id": room.id, "properties": {"before": before, "after": moved}}),
    )
    .await;
    app.put(format!("/locations/{}", root.id))
        .acting_as(&actor)
        .form([("name", "Gedung A"), ("parent_id", ""), ("is_active", "1")])
        .await
        .assert_redirect();
    assert!(Location::find_or_fail(root.id).await?.is_active);
    app.delete(format!("/locations/{}", room.id))
        .acting_as(&actor)
        .await
        .assert_status(405);
    app.assert_database_count("locations", 4).await;
    app.assert_database_count("activity_logs", 5).await;
    Ok(())
}

#[laravel::test]
async fn location_edit_options_exclude_self_and_all_descendants(app: Application) -> laravel::Result<()> {
    let actor = user_with_role("administrator").await?;
    let root = create!(Location { name: "Gedung A" }).await?;
    let floor = create!(Location {
        name: "Lantai 1",
        parent_id: Some(root.id)
    })
    .await?;
    let room = create!(Location {
        name: "Ruang TI",
        parent_id: Some(floor.id)
    })
    .await?;
    let other = create!(Location { name: "Gedung B" }).await?;
    app.get(format!("/locations/{}/edit", floor.id))
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("locations/Form")
        .equals("location.parent_id", root.id)
        .has_count("parents", 2)
        .satisfies("parents", |parents: Vec<serde_json::Value>| {
            parents
                .iter()
                .all(|parent| parent["id"] != floor.id && parent["id"] != room.id)
                && parents.iter().any(|parent| parent["id"] == other.id)
        });
    app.get(format!("/locations/{}/edit", root.id))
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("parents", 1);
    app.get("/locations/999999/edit")
        .acting_as(&actor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn location_filters_and_pagination_preserve_parent_search_and_status(app: Application) -> laravel::Result<()> {
    let actor = user_with_role("asset_manager").await?;
    let root = create!(Location { name: "Gedung A" }).await?;
    let other = create!(Location { name: "Gedung B" }).await?;
    for index in 0..16 {
        create!(Location {
            name: format!("Ruang {index:02}"),
            parent_id: Some(root.id)
        })
        .await?;
    }
    create!(Location {
        name: "Ruang lama",
        parent_id: Some(root.id),
        is_active: false
    })
    .await?;
    create!(Location {
        name: "Ruang 00",
        parent_id: Some(other.id)
    })
    .await?;
    app.get(format!(
        "/locations?search=Ruang&is_active=true&parent_id={}&page=2",
        root.id
    ))
    .acting_as(&actor)
    .await
    .assert_ok()
    .assert_inertia()
    .component("locations/Index")
    .equals("locations.total", 16)
    .has_count("locations.data", 1)
    .equals("locations.data.0.name", "Ruang 15")
    .equals("parent_id", root.id)
    .satisfies("locations.links", |links: Vec<serde_json::Value>| {
        links.iter().any(|link| {
            link["url"].as_str().is_some_and(|url| {
                url.contains("search=Ruang") && url.contains("is_active=true") && url.contains("parent_id=")
            })
        })
    });
    app.get("/locations?parent_id=0")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("locations.total", 2);
    app.get("/locations?is_active=false")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("locations.total", 1);
    app.get("/locations?search=TidakAda")
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("locations.data", 0);
    Ok(())
}
