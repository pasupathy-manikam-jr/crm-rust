//! PHP `ProductController` (`can:manage-catalog`): the catalog quote lines pick from.

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::json;

use crate::crm::{self, list::ListQuery};
use crate::i18n::tr;
use crate::models::Product;

#[laravel::input]
pub struct ProductForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(64), label = "SKU")]
    sku: Option<String>,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[validate(required, min_value(0), max_value(999_999_999_999.99), label = "price")]
    unit_price: Decimal,
    #[validate(required, min_value(0), max_value(100), label = "tax rate")]
    tax_rate: Decimal,
    active: Option<String>,
}

impl ValidatesRequest for ProductForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let editing: Option<u64> = request.route("product").and_then(|id| id.parse().ok());
        Ok(rules.field("sku", [Rule::unique(Product::sku).ignore(editing)]))
    }
}

impl ProductForm {
    fn is_active(&self) -> bool {
        self.active.as_deref().unwrap_or("active") == "active"
    }
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request);
    let search = query.get("search");
    let products = Product::query()
        .when(!search.is_empty(), |builder| {
            builder.filter(Product::name.contains(search) | Product::sku.contains(search))
        })
        .order_by(Product::active.desc())
        .order_by(Product::name)
        .paginate(50)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "products/index",
        props! {
            products => products,
            filters => json!({ "search": search }),
        },
    ))
}

pub async fn store(Valid(input): Valid<ProductForm>) -> laravel::Result<Redirect> {
    let product = create!(Product {
        name: &input.name,
        sku: input.sku.clone(),
        description: input.description.clone(),
        unit_price: input.unit_price.clone(),
        tax_rate: input.tax_rate.clone(),
        active: input.is_active(),
    })
    .await?;
    crm::toast("success", tr(":name added.", &[("name", &product.name)]))?;

    Ok(Redirect::back())
}

pub async fn update(mut product: Product, Valid(input): Valid<ProductForm>) -> laravel::Result<Redirect> {
    update!(product {
        name: &input.name,
        sku: input.sku.clone(),
        description: input.description.clone(),
        unit_price: input.unit_price.clone(),
        tax_rate: input.tax_rate.clone(),
        active: input.is_active(),
    })
    .await?;
    crm::toast("success", tr(":name updated.", &[("name", &product.name)]))?;

    Ok(Redirect::back())
}

/// Quote lines keep their own description and price, so deleting is safe.
pub async fn destroy(product: Product) -> laravel::Result<Redirect> {
    let name = product.name.clone();
    product.delete().await?;
    crm::toast("success", tr(":name deleted.", &[("name", &name)]))?;

    Ok(Redirect::back())
}
