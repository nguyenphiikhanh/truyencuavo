use laravel::db::{self, col};
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{AdminAuditLog, Author, Genre, Story, User};

#[laravel::input]
#[validate(authenticated)]
pub struct MergeInput {
    #[validate(min_value(1))]
    target_id: u64,
}

pub async fn store_author(
    Authenticated(actor): Authenticated<User>,
    author: Author,
    Valid(input): Valid<MergeInput>,
) -> laravel::Result<Redirect> {
    let source = author.id;
    let target = input.target_id;
    db::transaction(async |_| {
        let records = Author::query()
            .filter(Author::id.is_in([source, target]))
            .order_by(Author::id)
            .lock_for_update()
            .get()
            .await?;
        if records.len() != 2 {
            laravel::validation::invalid!(target_id => "Chọn một tác giả khác vẫn còn tồn tại.");
        }
        update!(Story::query().filter(Story::author_id.eq(source)) { author_id: target }).await?;
        Author::query().filter(Author::id.eq(source)).delete().await?;
        AdminAuditLog::record(actor.id, "merged", "author", source).await
    })
    .await?;
    inertia::flash("adminStatus", "Đã gộp tác giả và chuyển các truyện sang tác giả đích.")?;
    Ok(Redirect::to("/admin/tac-gia"))
}

pub async fn store_genre(
    Authenticated(actor): Authenticated<User>,
    genre: Genre,
    Valid(input): Valid<MergeInput>,
) -> laravel::Result<Redirect> {
    let source = genre.id;
    let target = input.target_id;
    db::transaction(async |_| {
        let records = Genre::query()
            .filter(Genre::id.is_in([source, target]))
            .order_by(Genre::id)
            .lock_for_update()
            .get()
            .await?;
        if records.len() != 2 {
            laravel::validation::invalid!(target_id => "Chọn một thể loại khác vẫn còn tồn tại.");
        }
        let already_linked = db::table("genre_story")
            .filter(col("genre_id").eq(target))
            .select(["story_id"]);
        let missing_links = db::table("genre_story")
            .filter(col("genre_id").eq(source) & !col("story_id").is_in(already_linked))
            .select((db::raw!("{target}"), "story_id"));
        db::table("genre_story")
            .insert_using(["genre_id", "story_id"], missing_links)
            .await?;
        Genre::query().filter(Genre::id.eq(source)).delete().await?;
        AdminAuditLog::record(actor.id, "merged", "genre", source).await
    })
    .await?;
    inertia::flash(
        "adminStatus",
        "Đã gộp thể loại và chuyển các truyện sang thể loại đích.",
    )?;
    Ok(Redirect::to("/admin/the-loai"))
}
