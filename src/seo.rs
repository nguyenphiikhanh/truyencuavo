use laravel::head::{self, Head, OgType, schema::Breadcrumbs};
use unicode_segmentation::UnicodeSegmentation;

pub fn absolute_url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url.trim_end_matches('/'))
}

pub fn listing(path: &str, title: &str, page: u64) {
    let canonical = if page <= 1 {
        absolute_url(path)
    } else {
        absolute_url(&format!("{path}?page={page}"))
    };
    let title = if page <= 1 {
        title.to_owned()
    } else {
        format!("{title} – Trang {page}")
    };
    head::merge(Head::new().title(title).canonical_url(canonical));
}

pub fn story(title: &str, slug: &str, description: &str) {
    let path = format!("/truyen/{slug}");
    head::merge(
        Head::new()
            .title(title)
            .description(excerpt(description, title))
            .canonical_url(absolute_url(&path))
            .og_type(OgType::Article)
            .schema(catalog_breadcrumbs().item(title, absolute_url(&path))),
    );
}

pub fn chapter(story_title: &str, story_slug: &str, title: &str, slug: &str, position: i32, body: &str) {
    let story_url = absolute_url(&format!("/truyen/{story_slug}"));
    let chapter_label = format!("Chương {position} · {title}");
    let title = format!("{chapter_label} – {story_title}");
    let url = format!("{story_url}/chuong/{slug}");
    head::merge(
        Head::new()
            .description(excerpt(body, &title))
            .title(title)
            .canonical_url(&url)
            .og_type(OgType::Article)
            .schema(
                catalog_breadcrumbs()
                    .item(story_title, story_url)
                    .item(chapter_label, url),
            ),
    );
}

fn catalog_breadcrumbs() -> Breadcrumbs {
    Breadcrumbs::new()
        .item("Trang chủ", absolute_url("/"))
        .item("Danh mục truyện", absolute_url("/truyen"))
}

pub(crate) fn excerpt(text: &str, fallback: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let source = if collapsed.is_empty() { fallback } else { &collapsed };
    let mut characters = source.graphemes(true);
    let mut result: String = characters.by_ref().take(156).collect();
    if characters.next().is_some() {
        result.push('…');
    }
    result
}
