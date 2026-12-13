use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_watchlist_shows_releases_when_one_request_fails(app: Application) {
    let http = client::fake()
        .with(
            "api.github.com/repos/laravel/rust/releases/latest",
            json!({
                "tag_name": "v0.3.0",
                "published_at": "2026-12-08T19:51:04Z",
                "html_url": "https://github.com/laravel/rust/releases/tag/v0.3.0"
            }),
        )
        .with(
            "api.github.com/repos/spatie/laravel-permission-rust/releases/latest",
            503,
        )
        .with(
            "api.github.com/repos/harris21/laravel-fuse-rust/releases/latest",
            json!({
                "tag_name": "v0.2.0",
                "published_at": "2026-12-11T13:19:55Z",
                "html_url": "https://github.com/harris21/laravel-fuse-rust/releases/tag/v0.2.0"
            }),
        )
        .prevent_stray_requests();

    app.get("/releases").await.assert_ok().assert_see_in_order(&[
        "laravel/rust",
        "v0.3.0",
        "spatie/laravel-permission-rust",
        "Release unavailable",
        "harris21/laravel-fuse-rust",
        "v0.2.0",
    ]);

    http.assert_sent_count(3);
}