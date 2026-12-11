use app::models::{Author, Chapter, Genre, Story, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_can_edit_and_publish_a_story_and_its_chapter(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { is_admin: true }).await?;
    let reader = User::factory().create().await?;
    app.post("/admin/tac-gia")
        .acting_as(&reader)
        .form([("name", "")])
        .await
        .assert_forbidden();
    app.post("/admin/tac-gia")
        .acting_as(&admin)
        .form([("name", "Hạ")])
        .await
        .assert_redirect_to("/admin");
    app.post("/admin/the-loai")
        .acting_as(&admin)
        .form([("name", "Đời thường"), ("slug", "doi-thuong")])
        .await
        .assert_redirect_to("/admin");

    let author = Author::query().first_or_fail().await?;
    let genre = Genre::query().first_or_fail().await?;
    let mut story_data = serde_json::json!({
        "title": "Nhà nhỏ", "slug": "nha-nho", "author_id": author.id,
        "description": "Một câu chuyện.", "genre_ids": [genre.id],
    });
    app.post("/admin/truyen")
        .acting_as(&admin)
        .json(story_data.clone())
        .await
        .assert_redirect();
    let story = Story::query().filter(Story::slug.eq("nha-nho")).first_or_fail().await?;
    assert_eq!(story.genres().count().await?, 1);
    app.get("/truyen/nha-nho").await.assert_not_found();

    let mut chapter_data = serde_json::json!({
        "title": "Mở đầu", "slug": "mo-dau", "position": 1, "body": "Bản nháp.",
    });
    app.post(format!("/admin/truyen/{}/chuong", story.id))
        .acting_as(&admin)
        .json(chapter_data.clone())
        .await
        .assert_redirect();
    let chapter = Chapter::query()
        .filter(Chapter::story_id.eq(story.id))
        .first_or_fail()
        .await?;
    let editor = format!("/admin/chuong/{}", chapter.id);
    app.get(&editor)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("body", "Bản nháp.");
    app.get(&editor).acting_as(&reader).await.assert_forbidden();
    let public_page = "/truyen/nha-nho/chuong/mo-dau";
    app.get(public_page).await.assert_not_found();

    story_data["published"] = true.into();
    let story_editor = format!("/admin/truyen/{}", story.id);
    app.put(&story_editor)
        .acting_as(&admin)
        .json(story_data.clone())
        .await
        .assert_redirect();
    app.get(public_page).await.assert_not_found();

    chapter_data["published"] = true.into();
    chapter_data["body"] = "Nội dung đã sửa.".into();
    app.put(&editor)
        .acting_as(&admin)
        .json(chapter_data)
        .await
        .assert_redirect();
    app.get(public_page)
        .await
        .assert_inertia()
        .equals("body", "Nội dung đã sửa.");

    story_data["published"] = false.into();
    app.put(&story_editor)
        .acting_as(&admin)
        .json(story_data)
        .await
        .assert_redirect();
    app.get(public_page).await.assert_not_found();

    app.get("/admin/nhat-ky")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 3)
        .equals("entries.data.0.action", "unpublished")
        .equals("entries.data.0.resource", "story")
        .equals("entries.data.1.action", "published")
        .equals("entries.data.1.resource", "chapter");

    Ok(())
}

#[laravel::test]
async fn admins_search_and_edit_taxonomy_without_changing_genre_urls(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { is_admin: true }).await?;
    let reader = User::factory().create().await?;
    let author = create!(Author { name: "Lam Sơn" }).await?;
    let genre = create!(Genre {
        name: "Đời thường",
        slug: "doi-thuong"
    })
    .await?;
    create!(Genre {
        name: "Kỳ ảo",
        slug: "ky-ao"
    })
    .await?;

    app.get("/admin/tac-gia?q=Lam")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Editorial/Taxonomy")
        .equals("records.total", 1);
    app.get("/admin/the-loai?q=doi-thuong")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("records.total", 1);
    app.put(format!("/admin/tac-gia/{}", author.id))
        .acting_as(&admin)
        .form([("name", "Lam Sơn Mới")])
        .await
        .assert_redirect();
    let updated = Author::query().filter(Author::id.eq(author.id)).first_or_fail().await?;
    assert_eq!(updated.name, "Lam Sơn Mới");

    let url = format!("/admin/the-loai/{}", genre.id);
    app.put(&url)
        .acting_as(&reader)
        .form([("name", "Khác")])
        .await
        .assert_forbidden();
    app.put(&url)
        .acting_as(&admin)
        .form([
            ("name", "Đời thường"),
            ("slug", "doi-url"),
            ("description", "Những chuyện nhỏ."),
        ])
        .await
        .assert_redirect();
    let updated = Genre::query().filter(Genre::id.eq(genre.id)).first_or_fail().await?;
    assert_eq!(updated.slug, "doi-thuong");
    assert_eq!(updated.description.as_deref(), Some("Những chuyện nhỏ."));
    Ok(())
}

#[laravel::test]
async fn scheduled_publication_uses_vietnam_time_for_catalog_and_sitemap(app: Application) -> laravel::Result<()> {
    use laravel::time::Timestamp;

    app.travel_to("2026-12-11T00:00:00Z".parse::<Timestamp>()?);
    let admin = create!(User::factory() { is_admin: true }).await?;
    let author = create!(Author { name: "Mai" }).await?;
    let mut story_input = serde_json::json!({
        "title": "Vườn Cam", "slug": "vuon-cam", "author_id": author.id, "description": "Một chuyến đi.",
        "published": true, "publish_at": "2026-12-11T08:00"
    });
    app.post("/admin/truyen")
        .acting_as(&admin)
        .json(story_input.clone())
        .await
        .assert_redirect();
    let story = Story::query()
        .filter(Story::slug.eq("vuon-cam"))
        .first_or_fail()
        .await?;
    assert_eq!(story.published_at, Some("2026-12-11T01:00:00Z".parse()?));
    let chapter_input = serde_json::json!({
        "title": "Mở đầu", "slug": "mo-dau", "position": 1, "body": "Một chương truyện.",
        "published": true, "publish_at": "2026-12-11T09:00"
    });
    app.post(format!("/admin/truyen/{}/chuong", story.id))
        .acting_as(&admin)
        .json(chapter_input.clone())
        .await
        .assert_redirect();
    let chapter = Chapter::query()
        .filter(Chapter::story_id.eq(story.id))
        .first_or_fail()
        .await?;
    assert_eq!(chapter.published_at, Some("2026-12-11T02:00:00Z".parse()?));

    app.get("/truyen/vuon-cam").await.assert_not_found();
    app.get("/truyen").await.assert_inertia().equals("stories.total", 0);
    app.get("/sitemap.xml").await.assert_dont_see("/sitemap-truyen.xml");

    app.travel_to("2026-12-11T01:00:00Z".parse::<Timestamp>()?);
    app.get("/truyen/vuon-cam")
        .await
        .assert_inertia()
        .equals("chapters", serde_json::json!([]));
    app.get("/truyen/vuon-cam/chuong/mo-dau").await.assert_not_found();
    app.get("/sitemap-chuong.xml").await.assert_not_found();

    app.travel_to("2026-12-11T02:00:00Z".parse::<Timestamp>()?);
    app.get("/truyen/vuon-cam/chuong/mo-dau").await.assert_ok();
    app.get("/sitemap-chuong.xml")
        .await
        .assert_see("/truyen/vuon-cam/chuong/mo-dau");

    let chapter_edit = format!("/admin/chuong/{}", chapter.id);
    let mut draft = chapter_input;
    draft["publish_at"] = serde_json::json!("2026-12-11T10:00");
    app.put(&chapter_edit)
        .acting_as(&admin)
        .json(draft.clone())
        .await
        .assert_redirect();
    app.get("/truyen/vuon-cam/chuong/mo-dau").await.assert_not_found();
    draft["publish_at"] = serde_json::json!("");
    app.put(&chapter_edit)
        .acting_as(&admin)
        .json(draft)
        .await
        .assert_redirect();
    app.get("/truyen/vuon-cam/chuong/mo-dau").await.assert_ok();

    story_input["published"] = serde_json::json!(false);
    story_input["publish_at"] = serde_json::Value::Null;
    app.put(format!("/admin/truyen/{}", story.id))
        .acting_as(&admin)
        .json(story_input)
        .await
        .assert_redirect();
    app.get("/truyen/vuon-cam/chuong/mo-dau").await.assert_not_found();
    app.get("/sitemap-chuong.xml").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn admins_merge_taxonomy_and_keep_all_story_associations(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { is_admin: true }).await?;
    let reader = User::factory().create().await?;
    let old_author = create!(Author { name: "Mai cũ" }).await?;
    let author = create!(Author { name: "Mai" }).await?;
    let old_genre = create!(Genre {
        name: "Kỳ ảo cũ",
        slug: "ky-ao-cu"
    })
    .await?;
    let genre = create!(Genre {
        name: "Kỳ ảo",
        slug: "ky-ao"
    })
    .await?;
    for slug in ["cong-khai", "ban-nhap"] {
        let story = create!(Story {
            author_id: old_author.id,
            title: slug,
            slug: slug,
            description: "Một chuyện.",
            published_at: (slug == "cong-khai").then(laravel::now),
        })
        .await?;
        story.genres().attach(old_genre.id).await?;
        if slug == "cong-khai" {
            story.genres().attach(genre.id).await?;
        }
    }

    let author_url = format!("/admin/tac-gia/{}/gop", old_author.id);
    let genre_url = format!("/admin/the-loai/{}/gop", old_genre.id);
    app.post(&author_url)
        .acting_as(&reader)
        .json(serde_json::json!({ "target_id": author.id }))
        .await
        .assert_forbidden();
    app.post(&genre_url)
        .acting_as(&admin)
        .json(serde_json::json!({ "target_id": old_genre.id }))
        .await
        .assert_invalid(&["target_id"]);
    app.post(&author_url)
        .acting_as(&admin)
        .json(serde_json::json!({ "target_id": author.id }))
        .await
        .assert_redirect_to("/admin/tac-gia");
    app.post(&genre_url)
        .acting_as(&admin)
        .form([("target_id", genre.id.to_string())])
        .await
        .assert_redirect_to("/admin/the-loai");

    assert_eq!(Author::query().count().await?, 1);
    assert_eq!(Genre::query().count().await?, 1);
    let stories = Story::query().filter(Story::author_id.eq(author.id)).get().await?;
    assert_eq!(stories.len(), 2);
    for story in stories {
        let tags = story.genres().get().await?;
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].id, genre.id);
    }
    app.get("/the-loai/ky-ao")
        .await
        .assert_inertia()
        .equals("stories.total", 1);
    app.get("/the-loai/ky-ao-cu").await.assert_not_found();
    Ok(())
}
