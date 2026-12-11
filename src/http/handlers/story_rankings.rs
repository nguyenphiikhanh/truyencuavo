use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::Story;

#[laravel::query]
pub struct RankingFilters {
    period: Option<String>,
}

#[derive(db::FromRow, serde::Serialize)]
struct RankedStory {
    title: String,
    slug: String,
    reader_count: u64,
}

pub async fn index(Query(filters): Query<RankingFilters>) -> laravel::Result<Page> {
    let period = if filters.period.as_deref() == Some("week") {
        "week"
    } else {
        "day"
    };
    let now = laravel::now().in_tz("Asia/Ho_Chi_Minh")?;
    let first_date = if period == "week" {
        now.minus(6.days()).date()
    } else {
        now.date()
    };

    let ranked = db::table("daily_story_reads")
        .join("stories", col("stories.id").eq(col("daily_story_reads.story_id")))
        .filter(
            col("daily_story_reads.read_on").ge(first_date)
                & col("daily_story_reads.read_on").le(now.date())
                & Story::published_filter(),
        )
        .select((
            "stories.title",
            "stories.slug",
            db::raw!("COUNT(DISTINCT daily_story_reads.user_id)").alias("reader_count"),
        ))
        .group_by(["stories.id", "stories.title", "stories.slug"])
        .order_by(col("reader_count").desc())
        .order_by(col("stories.id").desc())
        .limit(25)
        .get::<RankedStory>()
        .await?;

    let path = if period == "week" {
        "/xep-hang?period=week"
    } else {
        "/xep-hang"
    };
    crate::seo::listing(path, "Bảng xếp hạng", 1);
    Ok(inertia::render("Stories/Rankings", props! { ranked, period }))
}
