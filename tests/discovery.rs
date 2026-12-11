use app::models::{Author, Chapter, Genre, Story, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn featured_stories_follow_admin_order_and_vietnamese_schedule(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-10T00:00:00Z".parse::<Timestamp>()?);
    let admin = create!(User::factory() { is_admin: true }).await?;
    let reader = User::factory().create().await?;
    let author = create!(Author { name: "Đông" }).await?;
    let first = create!(Story {
        author_id: author.id,
        title: "Cam",
        slug: "cam",
        description: "",
        published_at: laravel::now(),
    })
    .await?;
    let second = create!(Story {
        author_id: author.id,
        title: "Quýt",
        slug: "quyt",
        description: "",
        published_at: laravel::now(),
    })
    .await?;
    let draft = create!(Story {
        author_id: author.id,
        title: "Nháp",
        slug: "nhap",
        description: ""
    })
    .await?;

    let admin_path = "/admin/noi-bat";
    let first_path = format!("{admin_path}/{}", first.id);
    app.put(&first_path)
        .acting_as(&reader)
        .json(serde_json::json!({ "position": 1 }))
        .await
        .assert_forbidden();
    for (id, input) in [
        (
            first.id,
            serde_json::json!({ "position": 3, "starts_at": "", "ends_at": "" }),
        ),
        (
            second.id,
            serde_json::json!({ "position": 2, "starts_at": "2026-12-10T08:00", "ends_at": "2026-12-10T09:00" }),
        ),
        (draft.id, serde_json::json!({ "position": 1 })),
    ] {
        app.put(format!("{admin_path}/{id}"))
            .acting_as(&admin)
            .header("referer", admin_path)
            .json(input)
            .await
            .assert_redirect_to(admin_path);
    }
    app.get(admin_path)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("stories.data.1.starts_at", "2026-12-10T01:00:00Z");
    app.get("/")
        .await
        .assert_inertia()
        .has_count("featured", 1)
        .equals("featured.0.slug", "cam");

    app.travel_to("2026-12-10T01:00:00Z".parse::<Timestamp>()?);
    app.get("/")
        .await
        .assert_inertia()
        .has_count("featured", 2)
        .equals("featured.0.slug", "quyt")
        .equals("featured.1.slug", "cam");

    app.travel_to("2026-12-10T02:00:00Z".parse::<Timestamp>()?);
    app.get("/")
        .await
        .assert_inertia()
        .has_count("featured", 1)
        .equals("featured.0.slug", "cam");
    app.put(&first_path)
        .acting_as(&admin)
        .header("referer", admin_path)
        .json(serde_json::json!({ "position": null }))
        .await
        .assert_redirect_to(admin_path);
    app.get("/").await.assert_inertia().has_count("featured", 0);

    Ok(())
}

#[laravel::test]
async fn rankings_count_distinct_members_and_related_content_must_be_public(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-10T16:30:00Z".parse::<Timestamp>()?);
    let first_reader = User::factory().create().await?;
    let second_reader = User::factory().create().await?;
    let author = create!(Author { name: "Vân" }).await?;
    let genre = create!(Genre {
        name: "Tản văn",
        slug: "tan-van"
    })
    .await?;
    let story = create!(Story {
        author_id: author.id,
        title: "Cam",
        slug: "cam",
        description: "",
        published_at: laravel::now()
    })
    .await?;
    let mut related = create!(Story {
        author_id: author.id,
        title: "Quýt",
        slug: "quyt",
        description: "",
        published_at: laravel::now()
    })
    .await?;
    let draft = create!(Story {
        author_id: author.id,
        title: "Nháp",
        slug: "nhap",
        description: ""
    })
    .await?;
    for item in [&story, &related, &draft] {
        item.genres().attach(genre.id).await?;
    }
    for item in [&story, &related] {
        create!(Chapter {
            story_id: item.id,
            title: "Đầu",
            slug: "dau",
            position: 1,
            body: "Nội dung.",
            published_at: laravel::now()
        })
        .await?;
    }
    let event = "/truyen/cam/chuong/dau/tien-do";
    for _ in 0..2 {
        app.post(event).acting_as(&first_reader).await.assert_no_content();
    }
    app.post("/truyen/quyt/chuong/dau/tien-do")
        .acting_as(&second_reader)
        .await
        .assert_no_content();
    app.get("/xep-hang").await.assert_inertia().has_count("ranked", 2);
    app.get("/truyen/cam")
        .await
        .assert_inertia()
        .has_count("related", 1)
        .equals("related.0.slug", "quyt");

    app.travel_to("2026-12-10T17:30:00Z".parse::<Timestamp>()?);
    app.get("/xep-hang").await.assert_inertia().has_count("ranked", 0);
    for reader in [&first_reader, &second_reader] {
        app.post(event).acting_as(reader).await.assert_no_content();
    }
    app.get("/xep-hang")
        .await
        .assert_inertia()
        .equals("ranked.0.reader_count", 2);
    app.get("/xep-hang?period=week")
        .await
        .assert_inertia()
        .has_count("ranked", 2)
        .equals("ranked.0.reader_count", 2);

    update!(related {
        published_at: None::<Timestamp>
    })
    .await?;
    app.get("/truyen/cam").await.assert_inertia().has_count("related", 0);
    app.get("/xep-hang?period=week")
        .await
        .assert_inertia()
        .has_count("ranked", 1);

    app.travel_to("2026-12-18T00:00:00Z".parse::<Timestamp>()?);
    app.get("/xep-hang?period=week")
        .await
        .assert_inertia()
        .has_count("ranked", 0);
    Ok(())
}
