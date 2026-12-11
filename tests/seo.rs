use app::models::{Author, Chapter, Story};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn public_metadata_and_private_indexing_rules(app: Application) -> laravel::Result<()> {
    let author = create!(Author { name: "Mai" }).await?;
    let story = create!(Story {
        author_id: author.id,
        title: "Vườn Quýt",
        slug: "vuon-quyt",
        description: "Một  chuyến\nđi.",
        published_at: laravel::now(),
    })
    .await?;
    create!(Chapter {
        story_id: story.id,
        title: "Mở đầu",
        slug: "mo-dau",
        position: 1,
        body: "Chuyện bắt đầu từ một vườn quýt.",
        published_at: laravel::now(),
    })
    .await?;

    let home = app.get("/robots.txt").await;
    let robots = home.text();
    let base = robots
        .lines()
        .find_map(|line| line.strip_prefix("Sitemap: "))
        .and_then(|url| url.strip_suffix("/sitemap.xml"))
        .expect("robots.txt must advertise the sitemap");

    app.get("/truyen/vuon-quyt?utm_source=example")
        .await
        .assert_ok()
        .assert_head()
        .title("Vườn Quýt · Vị Cam Quýt")
        .meta("description", "Một chuyến đi.")
        .meta("og:type", "article")
        .link("canonical", &format!("{base}/truyen/vuon-quyt"))
        .schema("BreadcrumbList")
        .missing("robots");
    app.get("/truyen/vuon-quyt/chuong/mo-dau")
        .await
        .assert_ok()
        .assert_head()
        .meta("description", "Chuyện bắt đầu từ một vườn quýt.")
        .link("canonical", &format!("{base}/truyen/vuon-quyt/chuong/mo-dau"))
        .schema("BreadcrumbList");
    for url in ["/dang-nhap", "/truyen?q=cam", "/truyen?completed=true"] {
        app.get(url)
            .await
            .assert_ok()
            .assert_head()
            .meta("robots", "noindex, nofollow");
    }
    Ok(())
}

#[laravel::test]
async fn sitemaps_list_only_public_stories_and_chapters(app: Application) -> laravel::Result<()> {
    let author = create!(Author { name: "Mai" }).await?;
    let public = create!(Story {
        author_id: author.id,
        title: "Quýt",
        slug: "truyen-cong-khai",
        description: "",
        published_at: laravel::now(),
    })
    .await?;
    let draft = create!(Story {
        author_id: author.id,
        title: "Cam",
        slug: "truyen-nhap",
        description: "",
    })
    .await?;
    for (story_id, slug) in [(public.id, "chuong-cong-khai"), (draft.id, "chuong-truyen-nhap")] {
        create!(Chapter {
            story_id: story_id,
            title: slug,
            slug: slug,
            position: 1,
            body: "Nội dung.",
            published_at: laravel::now(),
        })
        .await?;
    }
    create!(Chapter {
        story_id: public.id,
        title: "Nháp",
        slug: "chuong-nhap",
        position: 2,
        body: "Nháp.",
    })
    .await?;

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8")
        .assert_see("/sitemap-pages.xml")
        .assert_see("/sitemap-truyen.xml?page=1")
        .assert_see("/sitemap-chuong.xml?page=1");
    app.get("/sitemap-truyen.xml?page=1")
        .await
        .assert_ok()
        .assert_see("/truyen/truyen-cong-khai")
        .assert_dont_see("/truyen/truyen-nhap");
    app.get("/sitemap-chuong.xml?page=1")
        .await
        .assert_ok()
        .assert_see("/truyen/truyen-cong-khai/chuong/chuong-cong-khai")
        .assert_dont_see("chuong-nhap")
        .assert_dont_see("chuong-truyen-nhap");
    app.get("/sitemap-chuong.xml?page=2").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn genre_landing_indexes_only_described_genres_with_public_content(app: Application) -> laravel::Result<()> {
    use app::models::Genre;

    let author = create!(Author { name: "Mai" }).await?;
    let genre = create!(Genre {
        name: "Đời thường",
        slug: "doi-thuong",
        description: "Những chuyện nhỏ."
    })
    .await?;
    let unedited = create!(Genre {
        name: "Kỳ ảo",
        slug: "ky-ao"
    })
    .await?;
    let story = create!(Story {
        author_id: author.id,
        title: "Vườn Quýt",
        slug: "vuon-quyt",
        description: "",
        published_at: laravel::now(),
    })
    .await?;
    story.genres().attach(genre.id).await?;
    story.genres().attach(unedited.id).await?;

    app.get("/the-loai/doi-thuong?utm_source=test")
        .await
        .assert_ok()
        .assert_head()
        .title("Truyện Đời thường · Vị Cam Quýt")
        .meta("description", "Những chuyện nhỏ.")
        .missing("robots");
    app.get("/the-loai/doi-thuong")
        .await
        .assert_inertia()
        .component("Stories/Index")
        .equals("stories.total", 1)
        .equals("landing.slug", "doi-thuong");
    app.get("/the-loai/ky-ao")
        .await
        .assert_head()
        .meta("robots", "noindex, nofollow");
    app.get("/the-loai/khong-ton-tai").await.assert_not_found();
    app.get("/sitemap.xml").await.assert_see("/sitemap-the-loai.xml?page=1");
    app.get("/sitemap-the-loai.xml?page=1")
        .await
        .assert_ok()
        .assert_see("/the-loai/doi-thuong")
        .assert_dont_see("/the-loai/ky-ao");
    Ok(())
}
