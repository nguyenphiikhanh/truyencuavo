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
