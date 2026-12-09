use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn readers_can_register_sign_out_and_sign_back_in(app: Application) {
    let registration = app
        .post("/dang-ky")
        .form([("username", "docgia"), ("password", "matkhau8")])
        .await;
    registration.assert_redirect_to("/tai-khoan").assert_authenticated();

    let logout = app.post("/dang-xuat").with_cookies_from(&registration).await;
    logout.assert_redirect_to("/").assert_guest();

    app.post("/dang-nhap")
        .form([("username", "docgia"), ("password", "matkhau8")])
        .await
        .assert_redirect_to("/tai-khoan")
        .assert_authenticated();
}

#[laravel::test]
async fn registration_rejects_invalid_lengths_and_existing_usernames(app: Application) {
    app.post("/dang-ky")
        .form([("username", "12345"), ("password", "1234567")])
        .await
        .assert_invalid(&["username", "password"]);

    app.post("/dang-ky")
        .form([("username", "123456789012345678901"), ("password", "12345678901234567")])
        .await
        .assert_invalid(&["username", "password"]);

    let form = [("username", "12345678901234567890"), ("password", "1234567890123456")];
    app.post("/dang-ky").form(form).await.assert_authenticated();
    app.post("/dang-ky").form(form).await.assert_invalid(&["username"]);
}

#[laravel::test]
async fn the_admin_route_requires_an_admin_account(app: Application) -> laravel::Result<()> {
    app.get("/admin").await.assert_redirect_to("/dang-nhap");

    let reader = User::factory().create().await?;
    app.get("/admin").acting_as(&reader).await.assert_forbidden();

    let candidate = create!(User::factory() { username: "quantri" }).await?;
    app.command("user:grant-admin quantri").await.assert_successful();

    let admin = User::find_or_fail(candidate.id).await?;
    app.get("/admin").acting_as(&admin).await.assert_ok();

    Ok(())
}
