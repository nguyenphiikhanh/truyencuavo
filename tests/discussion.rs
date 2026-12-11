use app::models::{Author, Chapter, Story, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use unicode_segmentation::UnicodeSegmentation;

#[laravel::test]
async fn comments_validate_quotes_and_can_be_reported_hidden_and_restored(app: Application) -> laravel::Result<()> {
    let reader = create!(User::factory() { username: "bandoc", password: "password" }).await?;
    let admin = create!(User::factory() { is_admin: true }).await?;
    let author = create!(Author { name: "Hạ" }).await?;
    let story = create!(Story {
        author_id: author.id,
        title: "Quýt Mùa Đông",
        slug: "quyt-mua-dong",
        description: "Một câu chuyện.",
        published_at: laravel::now(),
    })
    .await?;
    let mut chapter = create!(Chapter {
        story_id: story.id,
        title: "Vườn",
        slug: "vuon",
        position: 1,
        body: format!("{}{}{}", "a\u{0301}".repeat(100), "x".repeat(30), "ă".repeat(100)),
        published_at: laravel::now(),
    })
    .await?;
    let read_path = "/truyen/quyt-mua-dong/chuong/vuon";
    let comment_path = format!("{read_path}/binh-luan");
    let guest = app.get(&comment_path).await;
    guest.assert_redirect_to("/dang-nhap");
    app.post("/dang-nhap")
        .with_cookies_from(&guest)
        .form([("username", "bandoc"), ("password", "password")])
        .await
        .assert_redirect_to(&comment_path);

    app.post(&comment_path)
        .acting_as(&reader)
        .json(serde_json::json!({
            "body": "Đoạn này hay.", "quote": "Trích dẫn không tồn tại."
        }))
        .await
        .assert_invalid(&["quote"]);

    for (length, quote) in [
        (
            199,
            format!("{}{}", "a\u{0301}".repeat(100), "x".repeat(30) + &"ă".repeat(69)),
        ),
        (
            200,
            format!("{}{}{}", "a\u{0301}".repeat(100), "x".repeat(30), "ă".repeat(70)),
        ),
        (
            201,
            format!("{}{}{}", "a\u{0301}".repeat(100), "x".repeat(30), "ă".repeat(71)),
        ),
        (230, chapter.body.clone()),
    ] {
        app.post(&comment_path)
            .acting_as(&reader)
            .json(serde_json::json!({
                "body": "Cảm nhận của mình.", "quote": quote,
            }))
            .await
            .assert_redirect();
        let response = app.get(read_path).await;
        let page = response.assert_inertia();
        let excerpt = page
            .prop("comments.data.0.quote")
            .and_then(serde_json::Value::as_str)
            .expect("visible quote");
        assert_eq!(excerpt.graphemes(true).count(), length.min(200));
        if length <= 200 {
            assert_eq!(excerpt, quote);
        } else {
            assert!(excerpt.starts_with("a\u{0301}"));
            assert!(excerpt.contains(" .... "));
            assert!(excerpt.ends_with("ă"));
        }
    }

    app.post(&comment_path)
        .acting_as(&reader)
        .form([("body", "Bình luận không trích dẫn.")])
        .await
        .assert_redirect();
    let response = app.get(read_path).await;
    let page = response.assert_inertia();
    page.equals("comments.data.0.quote", serde_json::Value::Null)
        .missing("comments.data.0.user");
    let comment = page
        .prop("comments.data.0.id")
        .and_then(serde_json::Value::as_u64)
        .unwrap();

    let report_path = format!("/binh-luan/{comment}/bao-cao");
    for _ in 0..2 {
        app.post(&report_path)
            .acting_as(&reader)
            .form([("reason", "Cần kiểm tra nội dung.")])
            .await
            .assert_redirect();
    }
    app.get("/admin/binh-luan").acting_as(&reader).await.assert_forbidden();
    app.get("/admin/binh-luan")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("comments.data.0.reports", 1)
        .equals("comments.data.0.reports.0.reason", "Cần kiểm tra nội dung.");
    let moderation = format!("/admin/binh-luan/{comment}");
    app.put(&moderation)
        .acting_as(&admin)
        .header("referer", "/admin/binh-luan")
        .form([("action", "hide")])
        .await
        .assert_redirect();
    app.get(read_path).await.assert_inertia().has_count("comments.data", 4);
    app.get("/admin/binh-luan?status=hidden")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("comments.data", 1);
    app.put(&moderation)
        .acting_as(&admin)
        .header("referer", "/admin/binh-luan?status=hidden")
        .form([("action", "restore")])
        .await
        .assert_redirect();
    app.get(read_path).await.assert_inertia().has_count("comments.data", 5);

    update!(chapter {
        body: "Nội dung chương đã đổi."
    })
    .await?;
    app.post(&comment_path)
        .acting_as(&reader)
        .json(serde_json::json!({ "body": "Nội dung đang soạn.", "quote": "ăăă" }))
        .await
        .assert_invalid(&["quote"]);

    Ok(())
}

#[laravel::test]
async fn each_member_has_one_editable_story_rating(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let other = User::factory().create().await?;
    let author = create!(Author { name: "Thu" }).await?;
    create!(Story {
        author_id: author.id,
        title: "Cam",
        slug: "cam",
        description: "Một truyện.",
        published_at: laravel::now(),
    })
    .await?;
    for score in ["1", "5"] {
        app.post("/truyen/cam/danh-gia")
            .acting_as(&reader)
            .form([("score", score)])
            .await
            .assert_redirect_to("/truyen/cam");
    }
    app.post("/truyen/cam/danh-gia")
        .acting_as(&other)
        .form([("score", "4")])
        .await
        .assert_redirect();
    app.post("/truyen/cam/danh-gia")
        .acting_as(&other)
        .form([("score", "7")])
        .await
        .assert_invalid(&["score"]);
    app.get("/truyen/cam")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("ratingCount", 2)
        .equals("ratingAverage", 45)
        .equals("myRating", 5);
    app.get("/truyen/cam")
        .await
        .assert_inertia()
        .equals("myRating", serde_json::Value::Null);
    Ok(())
}
