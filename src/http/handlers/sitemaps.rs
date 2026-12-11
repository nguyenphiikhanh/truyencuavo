use std::fmt::Write;

use laravel::db::{self, Builder, col};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::{models::Story, seo};

const BATCH: u64 = 10_000;
const HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";

#[laravel::query]
pub struct SitemapPage {
    #[default = 1]
    #[validate(min_value(1))]
    page: u64,
}

#[derive(db::FromRow)]
struct SitemapStory {
    slug: String,
    updated_at: Timestamp,
}

#[derive(db::FromRow)]
struct SitemapChapter {
    story_slug: String,
    slug: String,
    updated_at: Timestamp,
}

pub async fn robots() -> Response {
    format!(
        "User-agent: *\nAllow: /\nSitemap: {}\n",
        seo::absolute_url("/sitemap.xml")
    )
    .with_header("content-type", "text/plain; charset=utf-8")
}

pub async fn index() -> laravel::Result<Response> {
    let mut xml = format!("{HEADER}<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    append_sitemap(&mut xml, "/sitemap-pages.xml");
    let story_batches = Story::published().count().await?.div_ceil(BATCH);
    let chapter_batches = public_chapters().count().await?.div_ceil(BATCH);
    let genre_batches = public_genres().count().await?.div_ceil(BATCH);
    for (name, pages) in [
        ("truyen", story_batches),
        ("chuong", chapter_batches),
        ("the-loai", genre_batches),
    ] {
        for page in 1..=pages {
            append_sitemap(&mut xml, &format!("/sitemap-{name}.xml?page={page}"));
        }
    }
    xml.push_str("</sitemapindex>\n");
    Ok(xml_response(xml))
}

pub async fn pages() -> Response {
    let mut xml = urlset();
    for path in ["/", "/truyen", "/xep-hang"] {
        append_url(&mut xml, path, None);
    }
    finish_urlset(xml)
}

pub async fn stories(Query(input): Query<SitemapPage>) -> laravel::Result<Response> {
    let offset = (input.page - 1).checked_mul(BATCH).ok_or_else(|| laravel::abort(404))?;
    let stories = db::table("stories")
        .filter(Story::published_filter())
        .select(["slug", "updated_at"])
        .order_by("id")
        .offset(offset)
        .limit(BATCH)
        .get::<SitemapStory>()
        .await?;
    if stories.is_empty() {
        return Err(laravel::abort(404));
    }
    let mut xml = urlset();
    for story in stories {
        append_url(&mut xml, &format!("/truyen/{}", story.slug), Some(story.updated_at));
    }
    Ok(finish_urlset(xml))
}

pub async fn chapters(Query(input): Query<SitemapPage>) -> laravel::Result<Response> {
    let offset = (input.page - 1).checked_mul(BATCH).ok_or_else(|| laravel::abort(404))?;
    let chapters = public_chapters()
        .select((
            col("stories.slug").alias("story_slug"),
            "chapters.slug",
            "chapters.updated_at",
        ))
        .order_by("chapters.id")
        .offset(offset)
        .limit(BATCH)
        .get::<SitemapChapter>()
        .await?;
    if chapters.is_empty() {
        return Err(laravel::abort(404));
    }
    let mut xml = urlset();
    for chapter in chapters {
        append_url(
            &mut xml,
            &format!("/truyen/{}/chuong/{}", chapter.story_slug, chapter.slug),
            Some(chapter.updated_at),
        );
    }
    Ok(finish_urlset(xml))
}

pub async fn genres(Query(input): Query<SitemapPage>) -> laravel::Result<Response> {
    let offset = (input.page - 1).checked_mul(BATCH).ok_or_else(|| laravel::abort(404))?;
    let genres = public_genres()
        .select(["slug", "updated_at"])
        .order_by("id")
        .offset(offset)
        .limit(BATCH)
        .get::<SitemapStory>()
        .await?;
    if genres.is_empty() {
        return Err(laravel::abort(404));
    }
    let mut xml = urlset();
    for genre in genres {
        append_url(&mut xml, &format!("/the-loai/{}", genre.slug), Some(genre.updated_at));
    }
    Ok(finish_urlset(xml))
}

fn public_genres() -> Builder {
    let story_ids = Story::published().select_column(Story::id);
    let genre_ids = db::table("genre_story")
        .filter(col("story_id").is_in(story_ids))
        .select(["genre_id"]);
    db::table("genres").filter(col("description").ne("") & col("id").is_in(genre_ids))
}

fn public_chapters() -> Builder {
    db::table("chapters")
        .join("stories", col("stories.id").eq(col("chapters.story_id")))
        .filter(Story::published_filter() & col("chapters.published_at").le(laravel::now()))
}

fn append_sitemap(xml: &mut String, path: &str) {
    let url = escape_xml(&seo::absolute_url(path));
    let _ = writeln!(xml, "  <sitemap><loc>{url}</loc></sitemap>");
}

fn append_url(xml: &mut String, path: &str, modified: Option<Timestamp>) {
    let url = escape_xml(&seo::absolute_url(path));
    let _ = write!(xml, "  <url><loc>{url}</loc>");
    if let Some(modified) = modified {
        let _ = write!(xml, "<lastmod>{modified}</lastmod>");
    }
    xml.push_str("</url>\n");
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn urlset() -> String {
    format!("{HEADER}<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n")
}

fn finish_urlset(mut xml: String) -> Response {
    xml.push_str("</urlset>\n");
    xml_response(xml)
}

fn xml_response(xml: String) -> Response {
    xml.with_header("content-type", "application/xml; charset=utf-8")
}
