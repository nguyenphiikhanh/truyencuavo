use laravel::db::{self, values};
use laravel::inertia;
use laravel::prelude::*;

use crate::models::{Chapter, ChapterComment, Story, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CommentReportInput {
    #[validate(required, min_length(5), max_length(500))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<CommentReportInput>,
) -> laravel::Result<Redirect> {
    let comment = ChapterComment::query()
        .filter(ChapterComment::id.eq(id) & ChapterComment::is_hidden.eq(false))
        .first_or_fail()
        .await?;
    let chapter = Chapter::query()
        .filter(Chapter::id.eq(comment.chapter_id) & Chapter::published_at.le(laravel::now()))
        .first_or_fail()
        .await?;
    let story = Story::published()
        .filter(Story::id.eq(chapter.story_id))
        .first_or_fail()
        .await?;
    db::table("comment_reports").upsert(
        [values! { comment_id: id, user_id: user.id, reason: input.reason, created_at: laravel::now(), updated_at: laravel::now() }],
        ["comment_id", "user_id"],
        ["comment_id"],
    ).await?;
    inertia::flash("commentStatus", "Đã tiếp nhận báo cáo bình luận.")?;
    Ok(Redirect::to(format!(
        "/truyen/{}/chuong/{}#binh-luan",
        story.slug, chapter.slug
    )))
}
