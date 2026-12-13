use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_repository_can_be_added_to_the_watchlist(app: Application) {
    let http = client::fake()
        .with(
            "api.github.com/repos/spatie/laravel-medialibrary-rust/releases/latest",
            json!({
                "tag_name": "v0.1.7",
                "published_at": "2026-12-07T13:31:54Z",
                "html_url": "https://github.com/spatie/laravel-medialibrary-rust/releases/tag/v0.1.7"
            }),
        )
        .prevent_stray_requests();

    app.post("/repositories")
        .form([("slug", "Spatie/laravel-medialibrary-rust")])
        .await
        .assert_redirect_to("/releases");

    app.assert_database_has(
        "watched_repositories",
        json!({ "slug": "spatie/laravel-medialibrary-rust" }),
    )
    .await;

    app.get("/releases")
        .await
        .assert_ok()
        .assert_see("spatie/laravel-medialibrary-rust")
        .assert_see("v0.1.7");

    http.assert_sent_count(1);
}
