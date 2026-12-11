use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Author;

#[laravel::input]
#[validate(authenticated)]
pub struct NewAuthor {
    #[validate(required, max_length(255), unique(Author::name))]
    name: String,
}

pub async fn store(Valid(input): Valid<NewAuthor>) -> laravel::Result<Redirect> {
    create!(Author { name: input.name }).await?;
    Ok(Redirect::to("/admin"))
}

#[laravel::query]
pub struct TaxonomyFilters {
    q: Option<String>,
}

pub async fn index(Query(filters): Query<TaxonomyFilters>) -> laravel::Result<Page> {
    let search: String = filters.q.unwrap_or_default().trim().chars().take(100).collect();
    let records = Author::query()
        .filter(Author::name.contains(&search))
        .order_by(Author::name)
        .paginate(24)
        .await?
        .with_query_string();
    let targets = Author::query()
        .order_by(Author::name)
        .get()
        .await?
        .into_iter()
        .map(|item| serde_json::json!({"id": item.id, "name": item.name}))
        .collect::<Vec<_>>();
    Ok(inertia::render(
        "Editorial/Taxonomy",
        props! { records, targets, search, kind => "tac-gia" },
    ))
}

#[laravel::input(fills = Author)]
#[validate(authenticated)]
pub struct UpdateAuthor {
    #[validate(required, max_length(255), unique(Author::name, ignore = route("author")))]
    name: String,
}

pub async fn update(mut author: Author, Valid(input): Valid<UpdateAuthor>) -> laravel::Result<Redirect> {
    update!(author { ..input }).await?;
    inertia::flash("adminStatus", "Đã lưu thay đổi.")?;
    Ok(Redirect::back())
}
