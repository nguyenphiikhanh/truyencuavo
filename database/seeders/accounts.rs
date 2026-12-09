use laravel::config::app::Environment;
use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

/// Create a demo reader in local and testing environments.
#[seeder]
pub async fn demo_accounts() -> laravel::Result<()> {
    let environment = &laravel::config().app.env;
    if !matches!(environment, Environment::Local | Environment::Testing) {
        return Ok(());
    }

    User::first_or_create(
        User::username.eq("docgia_demo"),
        create!(User {
            name: "Độc giả mẫu",
            password: "DocGia2026",
            ..
        }),
    )
    .await?;
    Ok(())
}
