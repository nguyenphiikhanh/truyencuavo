use app::models::{Author, Chapter, Story, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn following_is_repeatable_and_private_to_the_reader(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let other = User::factory().create().await?;
    let author = create!(Author { name: "Thu" }).await?;
    create!(Story {
        title: "Nhà Vườn",
        slug: "nha-vuon",
        author_id: author.id,
        description: "",
        published_at: laravel::now(),
    })
    .await?;

    app.get("/tu-truyen").await.assert_redirect_to("/dang-nhap");
    for _ in 0..2 {
        app.post("/truyen/nha-vuon/theo-doi")
            .acting_as(&reader)
            .await
            .assert_redirect_to("/truyen/nha-vuon");
    }
    app.get("/tu-truyen")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("stories.data", 1)
        .equals("stories.data.0.slug", "nha-vuon");
    app.get("/tu-truyen")
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("stories.data", 0);
    app.get("/truyen/nha-vuon")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("followed", true);
    for _ in 0..2 {
        app.delete("/truyen/nha-vuon/theo-doi")
            .acting_as(&reader)
            .await
            .assert_redirect_to("/truyen/nha-vuon");
    }
    app.get("/tu-truyen")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("stories.data", 0);

    Ok(())
}

#[laravel::test]
async fn readers_resume_the_latest_visible_chapter_and_keep_history_when_it_is_hidden(
    app: Application,
) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let other = User::factory().create().await?;
    let author = create!(Author { name: "Mai" }).await?;
    let mut story = create!(Story {
        title: "Quýt Ngọt",
        slug: "quyt-ngot",
        author_id: author.id,
        description: "",
        published_at: laravel::now(),
    })
    .await?;
    let mut first = create!(Chapter {
        story_id: story.id,
        title: "Đầu",
        slug: "dau",
        position: 1,
        body: "Đầu.",
        published_at: laravel::now(),
    })
    .await?;
    create!(Chapter {
        story_id: story.id,
        title: "Cuối",
        slug: "cuoi",
        position: 2,
        body: "Cuối.",
        published_at: laravel::now(),
    })
    .await?;
    app.get("/truyen/quyt-ngot/chuong/dau")
        .acting_as(&reader)
        .await
        .assert_ok();
    app.get("/lich-su")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("stories.data", 0);

    for slug in ["dau", "cuoi", "cuoi", "dau"] {
        app.post(format!("/truyen/quyt-ngot/chuong/{slug}/tien-do"))
            .acting_as(&reader)
            .await
            .assert_no_content();
    }
    app.get("/truyen/quyt-ngot")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("resumeChapter", "dau");
    app.get("/lich-su")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("stories.data", 1)
        .equals("stories.data.0.chapter_slug", "dau");
    app.get("/lich-su")
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("stories.data", 0);

    update!(first {
        published_at: None::<laravel::time::Timestamp>
    })
    .await?;
    app.post("/truyen/quyt-ngot/chuong/dau/tien-do")
        .acting_as(&reader)
        .await
        .assert_not_found();
    app.get("/lich-su")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("stories.data.0.slug", "quyt-ngot")
        .equals("stories.data.0.chapter_slug", Value::Null);
    app.get("/truyen/quyt-ngot")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("resumeChapter", Value::Null);

    update!(story {
        published_at: None::<laravel::time::Timestamp>
    })
    .await?;
    app.get("/lich-su")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("stories.data", 0);

    Ok(())
}
