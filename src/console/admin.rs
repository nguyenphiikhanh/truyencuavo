use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

/// Grant admin access to an existing account.
#[command("user:grant-admin")]
async fn grant_admin(username: String, console: &mut Console) -> laravel::Result<()> {
    let mut user = User::query()
        .filter(User::username.eq(&username))
        .first_or_fail()
        .await?;
    update!(user { is_admin: true }).await?;
    console.success("Đã cấp quyền quản trị.");
    Ok(())
}
