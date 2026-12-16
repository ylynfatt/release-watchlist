use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;
use crate::models::WatchedRepository;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}

#[seeder]
pub async fn watchlist() -> laravel::Result<()> {
    for slug in [
        "laravel/rust",
        "spatie/laravel-permission-rust",
        "harris21/laravel-fuse-rust",
    ] {
        WatchedRepository::first_or_create(WatchedRepository::slug.eq(slug), create!(WatchedRepository { .. })).await?;
    }

    Ok(())
}
