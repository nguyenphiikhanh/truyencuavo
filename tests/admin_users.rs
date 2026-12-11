use app::models::{AdminAuditLog, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn account_locks_revoke_existing_sessions_without_reviving_them_on_unlock(
    app: Application,
) -> laravel::Result<()> {
    let admin = create!(User::factory() { is_admin: true }).await?;
    let reader = create!(User::factory() { username: "docgia", password: "password" }).await?;
    let credentials = [("username", "docgia"), ("password", "password")];
    let first_session = app.post("/dang-nhap").form(credentials).await;
    first_session.assert_authenticated_as(&reader);
    let second_session = app.post("/dang-nhap").form(credentials).await;
    second_session.assert_authenticated_as(&reader);

    let path = format!("/admin/tai-khoan/{}", reader.id);
    let admin_page = "/admin/tai-khoan?q=docgia";
    app.get(admin_page).acting_as(&reader).await.assert_forbidden();
    app.get(admin_page)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("accounts.data", 1)
        .equals("accounts.data.0.username", "docgia")
        .missing("accounts.data.0.email");
    app.put(&path)
        .acting_as(&admin)
        .header("referer", admin_page)
        .json(serde_json::json!({ "is_admin": false, "is_locked": true }))
        .await
        .assert_redirect_to(admin_page);
    app.get("/tai-khoan")
        .with_cookies_from(&first_session)
        .await
        .assert_redirect_to("/dang-nhap");
    app.post("/dang-nhap")
        .form(credentials)
        .await
        .assert_invalid(&["username"])
        .assert_guest();

    app.put(&path)
        .acting_as(&admin)
        .header("referer", admin_page)
        .json(serde_json::json!({ "is_admin": true, "is_locked": false }))
        .await
        .assert_redirect_to(admin_page);
    app.get("/admin")
        .with_cookies_from(&second_session)
        .await
        .assert_redirect_to("/dang-nhap");
    let new_session = app.post("/dang-nhap").form(credentials).await;
    new_session.assert_authenticated_as(&reader);
    app.get("/admin").with_cookies_from(&new_session).await.assert_ok();

    app.get("/admin/nhat-ky")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 3)
        .equals("entries.data.0.action", "admin_granted")
        .equals("entries.data.0.resource_id", reader.id)
        .equals("entries.data.2.action", "user_locked")
        .equals("entries.data.2.actor.name", admin.name);

    Ok(())
}

#[laravel::test]
async fn the_last_active_admin_cannot_be_locked_or_demoted(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { is_admin: true }).await?;
    create!(User::factory() { is_admin: true, is_locked: true }).await?;
    let path = format!("/admin/tai-khoan/{}", admin.id);

    for change in [
        serde_json::json!({ "is_admin": false, "is_locked": false }),
        serde_json::json!({ "is_admin": true, "is_locked": true }),
    ] {
        app.put(&path)
            .acting_as(&admin)
            .header("referer", "/admin/tai-khoan")
            .json(change)
            .await
            .assert_invalid(&["is_admin"]);
    }

    let active = User::find_or_fail(admin.id).await?;
    assert!(active.is_admin && !active.is_locked);
    assert_eq!(AdminAuditLog::query().count().await?, 0);
    Ok(())
}
