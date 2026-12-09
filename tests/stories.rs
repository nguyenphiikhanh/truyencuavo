use app::models::{Author, Chapter, Genre, Story};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn readers_find_public_stories_by_title_author_genre_and_status(app: Application) -> laravel::Result<()> {
    let author = create!(Author { name: "Lam Sơn" }).await?;
    let genre = create!(Genre {
        name: "Phiêu lưu",
        slug: "phieu-luu"
    })
    .await?;
    let story = create!(Story {
        author_id: author.id,
        title: "Mùa Quýt",
        slug: "mua-quyt",
        description: "Một chuyến đi.",
        completed: true,
        published_at: laravel::now(),
    })
    .await?;
    story.genres().attach(genre.id).await?;
    create!(Story {
        author_id: author.id,
        title: "Bản nháp",
        slug: "ban-nhap",
        description: "Chưa công bố.",
    })
    .await?;

    for term in ["Mua", "lam"] {
        app.get(format!("/truyen?q={term}&genre={}&completed=true", genre.id))
            .await
            .assert_inertia()
            .component("Stories/Index")
            .equals("stories.total", 1)
            .equals("stories.data.0.slug", "mua-quyt")
            .equals("stories.data.0.author.name", "Lam Sơn");
    }
    app.get("/truyen?completed=false")
        .await
        .assert_inertia()
        .equals("stories.data", serde_json::json!([]));
    app.get("/truyen/ban-nhap").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn chapter_navigation_skips_drafts_and_hides_unpublished_stories(app: Application) -> laravel::Result<()> {
    let author = create!(Author { name: "Mai" }).await?;
    let public = create!(Story {
        author_id: author.id,
        title: "Vườn Quýt",
        slug: "vuon-quyt",
        description: "",
        published_at: laravel::now(),
    })
    .await?;
    let private = create!(Story {
        author_id: author.id,
        title: "Vườn Cam",
        slug: "vuon-cam",
        description: "",
    })
    .await?;
    create!(Chapter {
        story_id: public.id,
        title: "Đầu",
        slug: "dau",
        position: 1,
        body: "Chương đầu.",
        published_at: laravel::now()
    })
    .await?;
    create!(Chapter {
        story_id: public.id,
        title: "Nháp",
        slug: "nhap",
        position: 2,
        body: "Bản nháp."
    })
    .await?;
    create!(Chapter {
        story_id: public.id,
        title: "Cuối",
        slug: "cuoi",
        position: 3,
        body: "Chương cuối.",
        published_at: laravel::now()
    })
    .await?;
    create!(Chapter {
        story_id: private.id,
        title: "Riêng tư",
        slug: "dau",
        position: 1,
        body: "Riêng tư.",
        published_at: laravel::now()
    })
    .await?;

    app.get("/truyen/vuon-quyt")
        .await
        .assert_inertia()
        .component("Stories/Show")
        .missing("chapters.2")
        .equals("chapters.1.slug", "cuoi")
        .missing("chapters.1.body");

    app.get("/truyen/vuon-quyt/chuong/dau")
        .await
        .assert_inertia()
        .component("Stories/Read")
        .equals("body", "Chương đầu.")
        .equals("previous", Value::Null)
        .equals("next", "cuoi");

    app.get("/truyen/vuon-quyt/chuong/cuoi")
        .await
        .assert_inertia()
        .equals("previous", "dau")
        .equals("next", Value::Null);

    app.get("/truyen/vuon-quyt/chuong/nhap").await.assert_not_found();
    app.get("/truyen/vuon-cam/chuong/dau").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn readers_can_paginate_filtered_stories_and_open_a_story_without_chapters(
    app: Application,
) -> laravel::Result<()> {
    let author = create!(Author { name: "Lan" }).await?;
    let genre = create!(Genre {
        name: "Hài hước",
        slug: "hai-huoc"
    })
    .await?;
    for number in 1..=25 {
        let story = create!(Story {
            author_id: author.id,
            title: format!("Cam {number}"),
            slug: format!("cam-{number}"),
            description: "",
            completed: true,
            published_at: laravel::now(),
        })
        .await?;
        story.genres().attach(genre.id).await?;
    }

    let url = format!("/truyen?q=cam&genre={}&completed=true", genre.id);
    let response = app.get(&url).await;
    let page = response.assert_inertia();
    page.has_count("stories.data", 24);
    let next_page = page
        .prop("stories.next_page_url")
        .and_then(Value::as_str)
        .expect("next page URL");
    for parameter in ["q=cam", &format!("genre={}", genre.id), "completed=true", "page=2"] {
        assert!(next_page.contains(parameter), "Missing {parameter} in {next_page}");
    }
    app.get(format!("{url}&page=2"))
        .await
        .assert_inertia()
        .has_count("stories.data", 1);
    app.get("/truyen?genre=&completed=").await.assert_ok();
    app.get("/truyen/cam-1").await.assert_inertia().has_count("chapters", 0);

    Ok(())
}
