use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{ContentReport, User};

#[derive(db::FromRow, serde::Serialize, Default)]
struct ReportStats {
    total: u64,
    resolved: u64,
    average_seconds: Option<u64>,
}

#[laravel::query]
pub struct ReportFilters {
    status: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReportUpdate {
    #[validate(required, one_of("new", "in_progress", "resolved"))]
    status: String,
    #[validate(max_length(2000))]
    internal_note: Option<String>,
    assignee_id: Option<u64>,
}

pub async fn index(Query(filters): Query<ReportFilters>) -> laravel::Result<Page> {
    let mut query = ContentReport::query().with((ContentReport::story, ContentReport::chapter));
    let status = filters
        .status
        .filter(|status| matches!(status.as_str(), "new" | "in_progress" | "resolved"));
    if let Some(status) = &status {
        query = query.filter(ContentReport::status.eq(status));
    }
    let reports = query
        .order_by(ContentReport::created_at.desc())
        .order_by(ContentReport::id.desc())
        .paginate(24)
        .await?
        .with_query_string();
    let admins = User::query()
        .filter(User::is_admin.eq(true))
        .order_by(User::name)
        .get()
        .await?
        .into_iter()
        .map(|user| serde_json::json!({ "id": user.id, "name": user.name }))
        .collect::<Vec<_>>();

    let stats = db::table("content_reports")
        .select((
            db::raw!("COUNT(*)").alias("total"),
            db::raw!("COUNT(resolved_at)").alias("resolved"),
            db::raw!("CAST(ROUND(AVG(TIMESTAMPDIFF(SECOND, created_at, resolved_at))) AS UNSIGNED)")
                .alias("average_seconds"),
        ))
        .first::<ReportStats>()
        .await?
        .unwrap_or_default();

    Ok(inertia::render(
        "Editorial/Reports",
        props! { reports, status, admins, stats },
    ))
}

pub async fn update(Params(id): Params<u64>, Valid(input): Valid<ReportUpdate>) -> laravel::Result<Redirect> {
    if let Some(assignee_id) = input.assignee_id
        && !User::query()
            .filter(User::id.eq(assignee_id) & User::is_admin.eq(true))
            .exists()
            .await?
    {
        laravel::validation::invalid!(assignee_id => "Chọn một tài khoản có quyền quản trị.");
    }

    laravel::db::transaction(async |_| {
        let mut report = ContentReport::query()
            .filter(ContentReport::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let resolved_at =
            (input.status == "resolved").then(|| report.resolved_at.unwrap_or_else(|| laravel::now().timestamp()));
        update!(report {
            status: input.status,
            internal_note: input.internal_note,
            assignee_id: input.assignee_id,
            resolved_at,
        })
        .await
    })
    .await?;

    inertia::flash("reportStatus", "Đã cập nhật báo lỗi.")?;
    Ok(Redirect::back())
}
