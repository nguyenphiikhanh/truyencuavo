use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Genre;

#[laravel::input]
#[validate(authenticated)]
pub struct NewGenre {
    #[validate(required, max_length(255), unique(Genre::name))]
    name: String,
    #[validate(required, ascii, alpha_dash, max_length(255), unique(Genre::slug))]
    slug: String,
}

pub async fn store(Valid(input): Valid<NewGenre>) -> laravel::Result<Redirect> {
    create!(Genre {
        name: input.name,
        slug: input.slug
    })
    .await?;
    Ok(Redirect::to("/admin"))
}

#[laravel::query]
pub struct TaxonomyFilters {
    q: Option<String>,
}

pub async fn index(Query(filters): Query<TaxonomyFilters>) -> laravel::Result<Page> {
    let search: String = filters.q.unwrap_or_default().trim().chars().take(100).collect();
    let records = Genre::query()
        .filter(Genre::name.contains(&search) | Genre::slug.contains(&search))
        .order_by(Genre::name)
        .paginate(24)
        .await?
        .with_query_string();
    let targets = Genre::query()
        .order_by(Genre::name)
        .get()
        .await?
        .into_iter()
        .map(|item| serde_json::json!({"id": item.id, "name": item.name}))
        .collect::<Vec<_>>();
    Ok(inertia::render(
        "Editorial/Taxonomy",
        props! { records, targets, search, kind => "the-loai" },
    ))
}

#[laravel::input(fills = Genre)]
#[validate(authenticated)]
pub struct UpdateGenre {
    #[validate(required, max_length(255), unique(Genre::name, ignore = route("genre")))]
    name: String,
    #[validate(max_length(1200))]
    description: Option<String>,
}

pub async fn update(mut genre: Genre, Valid(input): Valid<UpdateGenre>) -> laravel::Result<Redirect> {
    update!(genre { ..input }).await?;
    inertia::flash("adminStatus", "Đã lưu thay đổi.")?;
    Ok(Redirect::back())
}
