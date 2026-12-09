mod accounts;
mod catalog;

use laravel::db::seeder;

pub use accounts::demo_accounts;
pub use catalog::story_catalog;

/// Seed the Vietnamese story catalog and local demo reader.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    story_catalog().await?;
    demo_accounts().await?;
    Ok(())
}
