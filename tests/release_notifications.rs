use app::console::releases::notify_new_releases;
use app::models::{User, WatchedRepository};
use app::notifications::{NewRelease, NewReleaseEmail};
use laravel::http::client;
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

fn release(slug: &str, tag: &str) -> serde_json::Value {
    json!({
        "tag_name": tag,
        "published_at": "2026-12-16T09:00:00Z",
        "html_url": format!("https://github.com/{slug}/releases/tag/{tag}")
    })
}

#[laravel::test]
async fn the_first_check_records_the_tag_without_notifying(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;
    create!(WatchedRepository { slug: "laravel/rust" }).await?;
    let _http = client::fake()
        .with(
            "api.github.com/repos/laravel/rust/releases/latest",
            release("laravel/rust", "v0.4.0"),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    notify_new_releases().await?;

    notifications.assert_nothing_sent();
    app.assert_database_has(
        "watched_repositories",
        json!({ "slug": "laravel/rust", "last_notified_tag": "v0.4.0" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_new_tag_emails_every_user_once(app: Application) -> laravel::Result<()> {
    let taylor = create!(User::factory() { name: "Taylor" }).await?;
    let abigail = create!(User::factory() { name: "Abigail" }).await?;
    create!(WatchedRepository {
        slug: "laravel/rust",
        last_notified_tag: Some("v0.3.0"),
    })
    .await?;
    let _http = client::fake()
        .with(
            "api.github.com/repos/laravel/rust/releases/latest",
            release("laravel/rust", "v0.4.0"),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    notify_new_releases().await?;

    notifications.assert_sent_times::<NewRelease>(2);
    notifications.assert_sent_to_where::<NewRelease>(&taylor, |sent| {
        sent.queued()
            && sent
                .mail()
                .is_some_and(|email| email.subject() == "laravel/rust v0.4.0 is out")
            && sent.mailable::<NewReleaseEmail>().is_some_and(|mail| {
                mail.name == "Taylor" && mail.url == "https://github.com/laravel/rust/releases/tag/v0.4.0"
            })
    });
    notifications.assert_sent_to::<NewRelease>(&abigail);
    app.assert_database_has(
        "watched_repositories",
        json!({ "slug": "laravel/rust", "last_notified_tag": "v0.4.0" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn each_release_is_only_announced_once(_app: Application) -> laravel::Result<()> {
    User::factory().create().await?;
    create!(WatchedRepository {
        slug: "laravel/rust",
        last_notified_tag: Some("v0.3.0"),
    })
    .await?;
    let _http = client::fake()
        .with(
            "api.github.com/repos/laravel/rust/releases/latest",
            release("laravel/rust", "v0.4.0"),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    notify_new_releases().await?;
    laravel::cache::flush().await?;
    notify_new_releases().await?;

    notifications.assert_sent_times::<NewRelease>(1);

    Ok(())
}

#[laravel::test]
async fn a_failed_lookup_skips_only_that_repository(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(WatchedRepository {
        slug: "laravel/rust",
        last_notified_tag: Some("v0.3.0"),
    })
    .await?;
    create!(WatchedRepository {
        slug: "spatie/laravel-permission-rust",
        last_notified_tag: Some("v0.1.2"),
    })
    .await?;
    let _http = client::fake()
        .with("api.github.com/repos/laravel/rust/releases/latest", 503)
        .with(
            "api.github.com/repos/spatie/laravel-permission-rust/releases/latest",
            release("spatie/laravel-permission-rust", "v0.1.3"),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    notify_new_releases().await?;

    notifications.assert_sent_times::<NewRelease>(1);
    notifications.assert_sent_to_where::<NewRelease>(&user, |sent| {
        sent.notification().repo == "spatie/laravel-permission-rust"
    });
    app.assert_database_has(
        "watched_repositories",
        json!({ "slug": "laravel/rust", "last_notified_tag": "v0.3.0" }),
    )
    .await;

    Ok(())
}
