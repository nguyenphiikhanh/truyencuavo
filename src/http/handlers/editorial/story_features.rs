use laravel::db::{self, col, values};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::DateTime};

use crate::models::Story;

#[derive(db::FromRow, serde::Serialize)]
struct FeatureEntry {
    id: u64,
    title: String,
    published_at: Option<Timestamp>,
    position: Option<i32>,
    starts_at: Option<Timestamp>,
    ends_at: Option<Timestamp>,
}

#[laravel::query]
pub struct FeatureFilters {
    q: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct FeatureInput {
    #[validate(min_value(1), max_value(999))]
    position: Option<i32>,
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    starts_at: Option<String>,
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    ends_at: Option<String>,
}

pub async fn index(Query(filters): Query<FeatureFilters>) -> laravel::Result<Page> {
    let search: String = filters.q.unwrap_or_default().trim().chars().take(100).collect();
    let mut query = db::table("stories")
        .left_join("story_features", col("story_features.story_id").eq(col("stories.id")))
        .select([
            "stories.id",
            "stories.title",
            "stories.published_at",
            "story_features.position",
            "story_features.starts_at",
            "story_features.ends_at",
        ]);
    if !search.is_empty() {
        query = query.filter(col("stories.title").contains(&search));
    }
    let stories = query
        .order_by(db::raw!("story_features.story_id IS NULL").asc())
        .order_by(col("story_features.position").asc())
        .order_by(col("stories.id").desc())
        .paginate::<FeatureEntry>(24)
        .await?
        .with_query_string();

    Ok(inertia::render("Editorial/Features", props! { stories, search }))
}

pub async fn update(story: Story, Valid(input): Valid<FeatureInput>) -> laravel::Result<Redirect> {
    let features = db::table("story_features");
    if let Some(position) = input.position {
        let starts_at = parse_local_date(input.starts_at)?;
        let ends_at = parse_local_date(input.ends_at)?;
        if let (Some(start), Some(end)) = (starts_at, ends_at)
            && end <= start
        {
            laravel::validation::invalid!(ends_at => "Giờ kết thúc phải sau giờ bắt đầu.");
        }
        features
            .upsert(
                [values! { story_id: story.id, position: position, starts_at: starts_at, ends_at: ends_at }],
                ["story_id"],
                ["position", "starts_at", "ends_at"],
            )
            .await?;
    } else {
        features.filter(col("story_id").eq(story.id)).delete().await?;
    }

    inertia::flash("adminStatus", "Đã cập nhật truyện nổi bật.")?;
    Ok(Redirect::back())
}

fn parse_local_date(text: Option<String>) -> laravel::Result<Option<Timestamp>> {
    let Some(text) = text else { return Ok(None) };
    let datetime = DateTime::strptime("%Y-%m-%dT%H:%M", &text)?.in_tz("Asia/Ho_Chi_Minh")?;
    Ok(Some(datetime.timestamp()))
}
