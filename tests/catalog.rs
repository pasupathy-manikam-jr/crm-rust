mod support;

use app::models::{Holiday, Product};
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_catalog_managers_edit_products(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.get("/products").acting_as(&crew.rep).await.assert_forbidden();
    app.post("/products")
        .from("/products")
        .acting_as(&crew.manager)
        .form([
            ("name", "Tracker"),
            ("unit_price", "450"),
            ("tax_rate", "8"),
            ("sku", "TRK-1"),
        ])
        .await
        .assert_redirect_back_without_errors();
    let product = Product::query()
        .filter(Product::name.eq("Tracker"))
        .first_or_fail()
        .await?;
    assert!(product.active);

    app.post("/products")
        .acting_as(&crew.admin)
        .form([
            ("name", "Copy"),
            ("unit_price", "-1"),
            ("tax_rate", "101"),
            ("sku", "TRK-1"),
        ])
        .await
        .assert_invalid_messages(&[("sku", "The SKU has already been taken.")])
        .assert_invalid(&["unit_price", "tax_rate"]);
    app.put(format!("/products/{}", product.id))
        .from("/products")
        .acting_as(&crew.admin)
        .form([
            ("name", "Tracker"),
            ("unit_price", "500"),
            ("tax_rate", "8"),
            ("sku", "TRK-1"),
            ("active", "inactive"),
        ])
        .await
        .assert_redirect_back_without_errors();
    assert!(!Product::find_or_fail(product.id).await?.active);

    app.get("/products?search=trk")
        .acting_as(&crew.manager)
        .await
        .assert_inertia()
        .component("products/index")
        .equals("products.total", 1)
        .equals("filters.search", "trk");
    app.delete(format!("/products/{}", product.id))
        .acting_as(&crew.manager)
        .await
        .assert_redirect();
    app.assert_database_count("products", 0).await;
    Ok(())
}

#[laravel::test]
async fn only_admins_manage_holidays(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let merdeka = [("date", "2026-08-31"), ("name", "Merdeka")];

    app.post("/holidays")
        .acting_as(&crew.manager)
        .form(merdeka)
        .await
        .assert_forbidden();
    app.post("/holidays")
        .from("/holidays")
        .acting_as(&crew.admin)
        .form(merdeka)
        .await
        .assert_redirect_back_without_errors();
    app.post("/holidays")
        .acting_as(&crew.admin)
        .form([("date", "2026-08-31"), ("name", "Again")])
        .await
        .assert_invalid_messages(&[("date", "That day is already a holiday.")]);
    app.post("/holidays")
        .acting_as(&crew.admin)
        .form([("date", "31/08/2026"), ("name", "Again")])
        .await
        .assert_invalid(&["date"]);

    let holiday = Holiday::query().first_or_fail().await?;
    assert_eq!(holiday.name, "Merdeka");
    app.put(format!("/holidays/{}", holiday.id))
        .from("/holidays")
        .acting_as(&crew.admin)
        .form([("date", "2026-08-31"), ("name", "Hari Merdeka")])
        .await
        .assert_redirect_back_without_errors();
    app.get("/holidays")
        .acting_as(&crew.admin)
        .await
        .assert_inertia()
        .component("holidays/index")
        .equals(
            "holidays.0",
            json!({ "id": holiday.id, "date": "2026-08-31", "name": "Hari Merdeka" }),
        )
        .equals(
            "businessHours",
            json!({ "enabled": true, "days": [1, 2, 3, 4, 5], "start": "09:00", "end": "18:00" }),
        );
    app.delete(format!("/holidays/{}", holiday.id))
        .acting_as(&crew.admin)
        .await
        .assert_redirect();
    app.assert_database_count("holidays", 0).await;
    Ok(())
}
