use app::models::{Author, Chapter, Genre, Story, User};
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn demo_seeders_are_repeatable_and_preserve_existing_edits(app: Application) -> laravel::Result<()> {
    app.command("db:seed").await.assert_successful();

    let mut story = Story::query()
        .filter(Story::slug.eq("mua-quyt-qua-hien"))
        .first_or_fail()
        .await?;
    update!(story {
        title: "Mùa Quýt Qua Hiên — đã biên tập"
    })
    .await?;
    app.command("db:seed").await.assert_successful();

    assert_eq!(Author::query().count().await?, 3);
    assert_eq!(Genre::query().count().await?, 5);
    assert_eq!(Story::query().count().await?, 6);
    assert_eq!(Chapter::query().count().await?, 10);
    assert_eq!(User::query().filter(User::username.eq("docgia_demo")).count().await?, 1);

    app.get("/truyen/mua-quyt-qua-hien")
        .await
        .assert_inertia()
        .equals("story.title", "Mùa Quýt Qua Hiên — đã biên tập")
        .has_count("chapters", 2);
    app.get("/truyen/mua-quyt-qua-hien/chuong/chuong-1")
        .await
        .assert_inertia()
        .equals("next", "chuong-3");
    app.get("/truyen/nha-ga-sau-canh-cua/chuong/chuong-1")
        .await
        .assert_not_found();
    app.post("/dang-nhap")
        .form([("username", "docgia_demo"), ("password", "DocGia2026")])
        .await
        .assert_authenticated();

    Ok(())
}
