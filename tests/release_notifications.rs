use app::console::releases::notify_new_releases;
use app::models::{User, WatchedRepository};
use app::notifications::{NewRelease, NewReleaseEmail};
use laravel::http::client;
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

const LARAVEL_RUST_RELEASES: &str = "api.github.com/repos/laravel/rust/releases?per_page=10";
const PERMISSION_RELEASES: &str = "api.github.com/repos/spatie/laravel-permission-rust/releases?per_page=10";

fn release(slug: &str, tag: &str) -> serde_json::Value {
    json!({
        "tag_name": tag,
        "published_at": "2026-12-16T09:00:00Z",
        "html_url": format!("https://github.com/{slug}/releases/tag/{tag}")
    })
}

/// A newest-first release list, as GitHub returns it.
fn releases(slug: &str, tags: &[&str]) -> serde_json::Value {
    tags.iter().map(|tag| release(slug, tag)).collect()
}

#[laravel::test]
async fn the_first_check_records_the_tag_without_notifying(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;
    create!(WatchedRepository { slug: "laravel/rust" }).await?;
    let _http = client::fake()
        .with(LARAVEL_RUST_RELEASES, releases("laravel/rust", &["v0.4.0", "v0.3.0"]))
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
        .with(LARAVEL_RUST_RELEASES, releases("laravel/rust", &["v0.4.0", "v0.3.0"]))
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
        .with(LARAVEL_RUST_RELEASES, releases("laravel/rust", &["v0.4.0", "v0.3.0"]))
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
        .with(LARAVEL_RUST_RELEASES, 503)
        .with(
            PERMISSION_RELEASES,
            releases("spatie/laravel-permission-rust", &["v0.1.3", "v0.1.2"]),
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

#[laravel::test]
async fn every_release_since_the_last_email_is_announced(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(WatchedRepository {
        slug: "laravel/rust",
        last_notified_tag: Some("v0.3.0"),
    })
    .await?;
    let _http = client::fake()
        .with(
            LARAVEL_RUST_RELEASES,
            releases("laravel/rust", &["v0.4.1", "v0.4.0", "v0.3.0", "v0.2.0"]),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    notify_new_releases().await?;

    notifications.assert_sent_times::<NewRelease>(2);
    for tag in ["v0.4.0", "v0.4.1"] {
        notifications.assert_sent_to_where::<NewRelease>(&user, |sent| sent.notification().release.tag_name == tag);
    }
    app.assert_database_has(
        "watched_repositories",
        json!({ "slug": "laravel/rust", "last_notified_tag": "v0.4.1" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn prereleases_and_drafts_are_not_announced(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(WatchedRepository {
        slug: "laravel/rust",
        last_notified_tag: Some("v0.3.0"),
    })
    .await?;
    let mut draft = release("laravel/rust", "v0.5.0");
    draft["draft"] = json!(true);
    let mut beta = release("laravel/rust", "v0.5.0-beta.1");
    beta["prerelease"] = json!(true);
    let _http = client::fake()
        .with(
            LARAVEL_RUST_RELEASES,
            json!([
                draft,
                beta,
                release("laravel/rust", "v0.4.0"),
                release("laravel/rust", "v0.3.0")
            ]),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    notify_new_releases().await?;

    notifications.assert_sent_times::<NewRelease>(1);
    notifications.assert_sent_to_where::<NewRelease>(&user, |sent| sent.notification().release.tag_name == "v0.4.0");
    app.assert_database_has(
        "watched_repositories",
        json!({ "slug": "laravel/rust", "last_notified_tag": "v0.4.0" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn only_the_newest_release_is_announced_when_the_last_tag_is_gone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(WatchedRepository {
        slug: "laravel/rust",
        last_notified_tag: Some("v0.1.0"),
    })
    .await?;
    let _http = client::fake()
        .with(
            LARAVEL_RUST_RELEASES,
            releases("laravel/rust", &["v0.4.0", "v0.3.0", "v0.2.0"]),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    notify_new_releases().await?;

    notifications.assert_sent_times::<NewRelease>(1);
    notifications.assert_sent_to_where::<NewRelease>(&user, |sent| sent.notification().release.tag_name == "v0.4.0");
    app.assert_database_has(
        "watched_repositories",
        json!({ "slug": "laravel/rust", "last_notified_tag": "v0.4.0" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_email_includes_the_release_notes(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(WatchedRepository {
        slug: "laravel/rust",
        last_notified_tag: Some("v0.3.0"),
    })
    .await?;
    let mut latest = release("laravel/rust", "v0.4.0");
    latest["body"] = json!("## Added\n\n- **Scoped bindings** for nested routes\n\n<script>alert(1)</script>");
    let _http = client::fake()
        .with(
            LARAVEL_RUST_RELEASES,
            json!([latest, release("laravel/rust", "v0.3.0")]),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    notify_new_releases().await?;

    notifications.assert_sent_to_where::<NewRelease>(&user, |sent| {
        let email = sent.mail().expect("the notification sends an email");
        let html = email.html().unwrap_or_default();
        let text = email.text().unwrap_or_default();

        html.contains("<h2>Release notes</h2>")
            && html.contains("<strong>Scoped bindings</strong> for nested routes")
            && !html.contains("<script>")
            && text.contains("Scoped bindings for nested routes")
    });

    Ok(())
}

#[laravel::test]
async fn the_email_leaves_out_release_notes_when_there_are_none(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(WatchedRepository {
        slug: "laravel/rust",
        last_notified_tag: Some("v0.3.0"),
    })
    .await?;
    let _http = client::fake()
        .with(LARAVEL_RUST_RELEASES, releases("laravel/rust", &["v0.4.0", "v0.3.0"]))
        .prevent_stray_requests();
    let notifications = notification::fake();

    notify_new_releases().await?;

    notifications.assert_sent_to_where::<NewRelease>(&user, |sent| {
        sent.mail()
            .and_then(|email| email.html())
            .is_some_and(|html| !html.contains("Release notes"))
    });

    Ok(())
}
