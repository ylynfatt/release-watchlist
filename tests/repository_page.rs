use app::models::{User, WatchedRepository};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

const RELEASES_URL: &str = "api.github.com/repos/laravel/rust/releases?per_page=10";

fn releases() -> serde_json::Value {
    json!([
        {
            "tag_name": "v0.4.0",
            "published_at": "2026-12-16T16:15:08Z",
            "html_url": "https://github.com/laravel/rust/releases/tag/v0.4.0",
            "body": "**Requires** laravel-rust 0.4."
        },
        {
            "tag_name": "v0.4.0-beta.1",
            "published_at": "2026-12-12T10:00:00Z",
            "html_url": "https://github.com/laravel/rust/releases/tag/v0.4.0-beta.1",
            "prerelease": true,
            "body": null
        },
        {
            "tag_name": "v0.3.0",
            "published_at": "2026-12-08T19:51:04Z",
            "html_url": "https://github.com/laravel/rust/releases/tag/v0.3.0",
            "body": ""
        }
    ])
}

async fn watch_laravel_rust() -> laravel::Result<WatchedRepository> {
    create!(WatchedRepository { slug: "laravel/rust" }).await
}

#[laravel::test]
async fn a_repository_page_lists_its_recent_releases(app: Application) -> laravel::Result<()> {
    let repository = watch_laravel_rust().await?;
    let http = client::fake().with(RELEASES_URL, releases()).prevent_stray_requests();

    let response = app.get(format!("/repositories/{}", repository.id)).await;
    let html = response.assert_ok().text();

    response.assert_see_in_order(&["laravel/rust", "v0.4.0", "v0.4.0-beta.1", "v0.3.0"]);
    assert!(html.contains(r#"<a class="tag" href="https://github.com/laravel/rust/releases/tag/v0.3.0">"#));
    assert!(html.contains(r#"datetime="2026-12-08T19:51:04Z""#));
    assert!(html.contains(">Dec 8, 2026</time>"));
    assert_eq!(
        html.matches(r#"class="badge-pre""#).count(),
        1,
        "only the pre-release is marked"
    );
    assert_eq!(
        html.matches(r#"<details class="notes">"#).count(),
        1,
        "only releases with notes expand"
    );
    assert!(html.contains("<strong>Requires</strong> laravel-rust 0.4."));
    assert!(html.contains(r#"<a href="https://github.com/laravel/rust">View on GitHub</a>"#));

    http.assert_sent(|request| request.url() == "https://api.github.com/repos/laravel/rust/releases?per_page=10");

    Ok(())
}

#[laravel::test]
async fn recent_releases_are_cached(app: Application) -> laravel::Result<()> {
    let repository = watch_laravel_rust().await?;
    let http = client::fake().with(RELEASES_URL, releases()).prevent_stray_requests();

    for _ in 0..2 {
        app.get(format!("/repositories/{}", repository.id)).await.assert_ok();
    }

    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn removing_a_repository_clears_its_cached_releases(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = watch_laravel_rust().await?;
    let http = client::fake()
        .with(RELEASES_URL, releases())
        .with("api.github.com/repos/laravel/rust", 200)
        .prevent_stray_requests();

    app.get(format!("/repositories/{}", repository.id)).await.assert_ok();
    app.delete(format!("/repositories/{}", repository.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/releases");
    app.post("/repositories")
        .acting_as(&user)
        .form([("slug", "laravel/rust")])
        .await
        .assert_redirect_to("/releases");
    let readded = WatchedRepository::query()
        .first()
        .await?
        .expect("repository was added again");
    app.get(format!("/repositories/{}", readded.id)).await.assert_ok();

    http.assert_sent_count(3);

    Ok(())
}

#[laravel::test]
async fn unknown_repositories_are_not_found(app: Application) {
    let http = client::fake().prevent_stray_requests();

    app.get("/repositories/999").await.assert_not_found();

    http.assert_nothing_sent();
}

#[laravel::test]
async fn the_page_says_when_github_cannot_be_reached(app: Application) -> laravel::Result<()> {
    let repository = watch_laravel_rust().await?;
    let _http = client::fake().with(RELEASES_URL, 503).prevent_stray_requests();

    app.get(format!("/repositories/{}", repository.id))
        .await
        .assert_ok()
        .assert_see("load this repository")
        .assert_dont_see(r#"class="list""#);

    Ok(())
}

#[laravel::test]
async fn the_page_says_when_there_are_no_releases(app: Application) -> laravel::Result<()> {
    let repository = watch_laravel_rust().await?;
    let _http = client::fake().with(RELEASES_URL, json!([])).prevent_stray_requests();

    app.get(format!("/repositories/{}", repository.id))
        .await
        .assert_ok()
        .assert_see("published any releases yet");

    Ok(())
}

#[laravel::test]
async fn each_watchlist_row_links_to_its_repository_page(app: Application) -> laravel::Result<()> {
    let repository = watch_laravel_rust().await?;
    let _http = client::fake()
        .with("api.github.com/repos/laravel/rust/releases/latest", 404)
        .prevent_stray_requests();

    let html = app.get("/releases").await.assert_ok().text();

    assert!(html.contains(&format!(
        r#"<a href="/repositories/{}">laravel/rust</a>"#,
        repository.id
    )));

    Ok(())
}
