use app::models::{User, WatchedRepository};
use app::notifications::NewRelease;
use laravel::http::client;
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

fn alerts_app() -> Application {
    app::testing::configure()
        .with_env("WATCHLIST_ALERT_EMAIL", "alerts@example.com")
        .create()
}

fn release(tag: &str) -> serde_json::Value {
    json!({
        "tag_name": tag,
        "published_at": "2026-12-16T09:00:00Z",
        "html_url": format!("https://github.com/laravel/rust/releases/tag/{tag}")
    })
}

#[laravel::test(app = alerts_app)]
async fn a_changed_release_sends_one_alert(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "alerts@example.com" }).await?;
    create!(WatchedRepository { slug: "laravel/rust" }).await?;
    let http = client::fake()
        .with(
            "api.github.com/repos/laravel/rust/releases/latest",
            client::sequence()
                .push(release("v0.3.0"))
                .push(release("v0.4.0"))
                .push(release("v0.4.0")),
        )
        .prevent_stray_requests();
    let alerts = notification::fake();

    app.command("watchlist:check-releases").await.assert_successful();
    alerts.assert_nothing_sent();

    app.command("watchlist:check-releases").await.assert_successful();
    alerts.assert_sent_to::<NewRelease>(&user);
    app.assert_database_has(
        "watched_repositories",
        json!({ "slug": "laravel/rust", "last_seen_tag": "v0.4.0" }),
    )
    .await;

    app.command("watchlist:check-releases").await.assert_successful();
    alerts.assert_sent_times::<NewRelease>(1);
    http.assert_sent_count(3);

    Ok(())
}
