use app::models::{Author, Chapter, ContentReport, Story, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn members_report_public_content_and_admins_can_assign_and_resolve_it(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let admin = create!(User::factory() { is_admin: true }).await?;
    let author = create!(Author { name: "Lâm" }).await?;
    let story = create!(Story {
        author_id: author.id,
        title: "Sân Vườn",
        slug: "san-vuon",
        description: "",
        published_at: laravel::now(),
    })
    .await?;
    let chapter = create!(Chapter {
        story_id: story.id,
        title: "Ngõ nhỏ",
        slug: "ngo-nho",
        position: 1,
        body: "Nội dung.",
        published_at: laravel::now(),
    })
    .await?;
    create!(Chapter {
        story_id: story.id,
        title: "Nháp",
        slug: "nhap",
        position: 2,
        body: "Bản nháp.",
    })
    .await?;

    let report_url = "/truyen/san-vuon/bao-loi";
    app.post(report_url)
        .form([("description", "Có lỗi chính tả.")])
        .await
        .assert_redirect_to("/dang-nhap");
    app.post(report_url)
        .acting_as(&reader)
        .form([("description", "Lỗi")])
        .await
        .assert_invalid(&["description"]);
    app.post(report_url)
        .acting_as(&reader)
        .form([("description", "Có lỗi chính tả."), ("chapter", "nhap")])
        .await
        .assert_not_found();
    app.post(report_url)
        .acting_as(&reader)
        .form([("description", "Sai tên nhân vật trong giới thiệu.")])
        .await
        .assert_redirect_to("/truyen/san-vuon");
    app.post(report_url)
        .acting_as(&reader)
        .form([("description", "Thiếu một dòng."), ("chapter", "ngo-nho")])
        .await
        .assert_redirect_to("/truyen/san-vuon/chuong/ngo-nho");

    let report = ContentReport::query()
        .filter(ContentReport::chapter_id.eq(chapter.id))
        .first_or_fail()
        .await?;
    assert_eq!(report.user_id, Some(reader.id));
    assert_eq!(report.status, "new");

    let admin_url = "/admin/bao-loi";
    let update_url = format!("{admin_url}/{}", report.id);
    app.get(admin_url).acting_as(&reader).await.assert_forbidden();
    app.put(&update_url)
        .acting_as(&reader)
        .form([("status", "resolved")])
        .await
        .assert_forbidden();
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("openReports", 2);
    app.get("/admin/bao-loi?status=new")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("reports.data", 2);

    app.put(&update_url)
        .acting_as(&admin)
        .header("referer", admin_url)
        .json(serde_json::json!({ "status": "resolved", "assignee_id": reader.id }))
        .await
        .assert_invalid(&["assignee_id"]);
    app.put(&update_url).acting_as(&admin).header("referer", admin_url)
        .json(serde_json::json!({ "status": "in_progress", "assignee_id": admin.id, "internal_note": "Kiểm tra bản nguồn." }))
        .await.assert_redirect_to(admin_url);
    app.get("/admin/bao-loi?status=in_progress")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("reports.data.0.story.title", "Sân Vườn")
        .equals("reports.data.0.chapter.title", "Ngõ nhỏ")
        .equals("reports.data.0.internal_note", "Kiểm tra bản nguồn.")
        .equals("reports.data.0.assignee_id", admin.id)
        .equals("reports.data.0.resolved_at", Value::Null);
    app.put(&update_url)
        .acting_as(&admin)
        .header("referer", admin_url)
        .json(serde_json::json!({ "status": "resolved", "assignee_id": admin.id, "internal_note": "Đã bổ sung." }))
        .await
        .assert_redirect_to(admin_url);
    let resolved = ContentReport::find_or_fail(report.id).await?;
    assert_eq!(resolved.status, "resolved");
    assert!(resolved.resolved_at.is_some());
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("openReports", 1);

    app.get("/admin/bao-loi?status=resolved")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("stats.total", 2)
        .equals("stats.resolved", 1)
        .has("stats.average_seconds");

    Ok(())
}
