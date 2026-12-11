use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{AdminAuditLog, ChapterComment, CommentReport, User};

#[laravel::query]
pub struct CommentFilters {
    status: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CommentUpdate {
    #[validate(required, one_of("hide", "restore", "dismiss"))]
    action: String,
}

pub async fn index(Query(filters): Query<CommentFilters>) -> laravel::Result<Page> {
    let status = filters
        .status
        .as_deref()
        .filter(|status| *status == "hidden")
        .unwrap_or("reported");
    let mut query = ChapterComment::query().with((ChapterComment::chapter, ChapterComment::reports));
    query = if status == "hidden" {
        query.filter(ChapterComment::is_hidden.eq(true))
    } else {
        query.has_where(ChapterComment::reports, CommentReport::resolved_at.is_null())
    };
    let comments = query
        .order_by(ChapterComment::id.desc())
        .paginate(20)
        .await?
        .with_query_string();
    Ok(inertia::render("Editorial/Comments", props! { comments, status }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<CommentUpdate>,
) -> laravel::Result<Redirect> {
    laravel::db::transaction(async |_| {
        let mut comment = ChapterComment::query()
            .filter(ChapterComment::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let action = match input.action.as_str() {
            "hide" => {
                update!(comment { is_hidden: true }).await?;
                "comment_hidden"
            }
            "restore" => {
                update!(comment { is_hidden: false }).await?;
                "comment_restored"
            }
            _ => "comment_reports_dismissed",
        };
        update!(CommentReport::query().filter(CommentReport::comment_id.eq(id) & CommentReport::resolved_at.is_null()) {
            resolved_at: laravel::now(),
        }).await?;
        AdminAuditLog::record(actor.id, action, "comment", id).await?;
        Ok(())
    })
    .await?;
    inertia::flash("adminStatus", "Đã cập nhật kiểm duyệt.")?;
    Ok(Redirect::back())
}
