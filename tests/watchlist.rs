use app::models::{User, WatchedRepository};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_watchlist_shows_releases_when_one_request_fails(app: Application) -> laravel::Result<()> {
    for slug in [
        "laravel/rust",
        "spatie/laravel-permission-rust",
        "harris21/laravel-fuse-rust",
    ] {
        create!(WatchedRepository { slug }).await?;
    }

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
        "harris21/laravel-fuse-rust",
        "v0.2.0",
        "laravel/rust",
        "v0.3.0",
        "spatie/laravel-permission-rust",
        "Release unavailable",
    ]);

    http.assert_sent_count(3);

    Ok(())
}

#[laravel::test]
async fn a_repository_can_be_added_to_the_watchlist(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let http = client::fake()
        .with("api.github.com/repos/spatie/laravel-medialibrary-rust", 200)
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
        .acting_as(&user)
        .form([("slug", "Spatie/laravel-medialibrary-rust")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see(r#"<p class="field-note success" role="status">Now watching spatie/laravel-medialibrary-rust.</p>"#)
        .assert_see("v0.1.7");

    app.assert_database_has(
        "watched_repositories",
        json!({ "slug": "spatie/laravel-medialibrary-rust" }),
    )
    .await;

    http.assert_sent(|request| request.url() == "https://api.github.com/repos/spatie/laravel-medialibrary-rust");
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn adding_a_watched_repository_again_does_not_duplicate_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let http = client::fake()
        .with("api.github.com/repos/laravel/rust", 200)
        .prevent_stray_requests();

    app.post("/repositories")
        .acting_as(&user)
        .form([("slug", "laravel/rust")])
        .await
        .assert_redirect_to("/releases")
        .assert_session_has("success", "Now watching laravel/rust.");

    app.post("/repositories")
        .acting_as(&user)
        .form([("slug", "Laravel/Rust")])
        .await
        .assert_redirect_to("/releases")
        .assert_session_has("info", "You're already watching laravel/rust.");

    app.assert_database_count("watched_repositories", 1).await;
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn the_already_watched_notice_is_shown_on_the_watchlist(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(WatchedRepository { slug: "laravel/rust" }).await?;
    let _http = client::fake()
        .with("api.github.com/repos/laravel/rust/releases/latest", 404)
        .prevent_stray_requests();

    app.post("/repositories")
        .acting_as(&user)
        .form([("slug", "laravel/rust")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see(r#"<p class="field-note info" role="status">"#)
        .assert_see("already watching laravel/rust.");

    Ok(())
}

#[laravel::test]
async fn repositories_must_be_an_owner_and_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let http = client::fake().prevent_stray_requests();
    for slug in ["", "laravel", "laravel/..", "https://github.com/laravel/rust"] {
        app.post("/repositories")
            .acting_as(&user)
            .from("/releases")
            .form([("slug", slug)])
            .await
            .assert_redirect_back_with_errors(&["slug"]);
    }

    app.assert_database_empty("watched_repositories").await;
    http.assert_nothing_sent();

    Ok(())
}

fn app_with_github_token() -> Application {
    app::testing::configure()
        .with_env("GITHUB_TOKEN", "secret-token")
        .create()
}

fn app_without_github_token() -> Application {
    app::testing::configure().with_env("GITHUB_TOKEN", "").create()
}

async fn view_watchlist_of_one(app: &Application) -> laravel::Result<client::HttpFake> {
    create!(WatchedRepository { slug: "laravel/rust" }).await?;

    let http = client::fake()
        .with("api.github.com/repos/laravel/rust", 200)
        .with(
            "api.github.com/repos/laravel/rust/releases/latest",
            json!({
                "tag_name": "v0.3.0",
                "published_at": "2026-12-08T19:51:04Z",
                "html_url": "https://github.com/laravel/rust/releases/tag/v0.3.0"
            }),
        )
        .prevent_stray_requests();

    app.get("/releases").await.assert_ok().assert_see("v0.3.0");

    Ok(http)
}

#[laravel::test(app = app_with_github_token)]
async fn github_requests_use_the_configured_token(app: Application) -> laravel::Result<()> {
    let http = view_watchlist_of_one(&app).await?;

    http.assert_sent(|request| request.has_header("authorization", "Bearer secret-token"));

    Ok(())
}

#[laravel::test(app = app_without_github_token)]
async fn github_requests_are_anonymous_without_a_token(app: Application) -> laravel::Result<()> {
    let http = view_watchlist_of_one(&app).await?;

    http.assert_not_sent(|request| request.header("authorization").is_some());

    Ok(())
}

#[laravel::test]
async fn a_repository_can_be_removed_from_the_watchlist(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = create!(WatchedRepository { slug: "laravel/rust" }).await?;

    app.delete(format!("/repositories/{}", repository.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/releases");

    app.assert_database_empty("watched_repositories").await;

    Ok(())
}

#[laravel::test]
async fn removing_an_unknown_repository_is_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.delete("/repositories/999")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn each_watched_repository_has_a_remove_button(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = create!(WatchedRepository { slug: "laravel/rust" }).await?;
    let _http = client::fake()
        .with("api.github.com/repos/laravel/rust/releases/latest", 404)
        .prevent_stray_requests();

    app.get("/releases")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see(&format!(r#"action="/repositories/{}""#, repository.id))
        .assert_see(r#"aria-label="Stop watching laravel/rust""#)
        .assert_see("Sign out");

    Ok(())
}

#[laravel::test]
async fn a_removed_repository_is_fetched_fresh_when_added_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let http = view_watchlist_of_one(&app).await?;
    let repository = WatchedRepository::query()
        .first()
        .await?
        .expect("repository was created");

    app.delete(format!("/repositories/{}", repository.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/releases");
    app.post("/repositories")
        .acting_as(&user)
        .form([("slug", "laravel/rust")])
        .await
        .assert_redirect_to("/releases");
    app.get("/releases").await.assert_ok().assert_see("v0.3.0");

    http.assert_sent_count(3);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_add_repositories(app: Application) {
    app.post("/repositories")
        .form([("slug", "laravel/rust")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_empty("watched_repositories").await;
}

#[laravel::test]
async fn guests_cannot_remove_repositories(app: Application) -> laravel::Result<()> {
    let repository = create!(WatchedRepository { slug: "laravel/rust" }).await?;

    app.delete(format!("/repositories/{}", repository.id))
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("watched_repositories", 1).await;

    Ok(())
}

#[laravel::test]
async fn guests_see_the_watchlist_without_controls(app: Application) -> laravel::Result<()> {
    let _http = view_watchlist_of_one(&app).await?;

    app.get("/releases")
        .await
        .assert_ok()
        .assert_see("v0.3.0")
        .assert_see(r#"href="/login""#)
        .assert_dont_see(r#"action="/repositories""#)
        .assert_dont_see("Stop watching");

    Ok(())
}

#[laravel::test]
async fn releases_for_more_repositories_than_run_at_once_keep_their_order(app: Application) -> laravel::Result<()> {
    let slugs: Vec<String> = (0..10).map(|n| format!("owner/repo-{n:02}")).collect();
    let mut http = client::fake();

    for (n, slug) in slugs.iter().enumerate() {
        create!(WatchedRepository { slug: slug.as_str() }).await?;

        let url = format!("api.github.com/repos/{slug}/releases/latest");
        http = if n == 4 {
            http.with(&url, 503)
        } else {
            http.with(
                &url,
                json!({
                    "tag_name": format!("v{n}.0.0"),
                    "published_at": "2026-12-08T19:51:04Z",
                    "html_url": format!("https://github.com/{slug}/releases/tag/v{n}.0.0")
                }),
            )
        };
    }
    let http = http.prevent_stray_requests();

    let mut expected = Vec::new();
    for (n, slug) in slugs.iter().enumerate() {
        expected.push(slug.clone());
        expected.push(if n == 4 {
            "Release unavailable".to_string()
        } else {
            format!("v{n}.0.0")
        });
    }
    let expected: Vec<&str> = expected.iter().map(String::as_str).collect();

    app.get("/releases").await.assert_ok().assert_see_in_order(&expected);

    http.assert_sent_count(10);

    Ok(())
}

#[laravel::test]
async fn repositories_that_do_not_exist_on_github_are_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = client::fake()
        .with("api.github.com/repos/laravel/does-not-exist", 404)
        .prevent_stray_requests();

    app.post("/repositories")
        .acting_as(&user)
        .from("/releases")
        .form([("slug", "laravel/does-not-exist")])
        .await
        .assert_redirect_back_with_errors(&["slug"])
        .assert_session_has_input("slug", "laravel/does-not-exist");

    app.assert_database_empty("watched_repositories").await;

    Ok(())
}

#[laravel::test]
async fn the_not_found_message_is_shown_on_the_watchlist(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = client::fake()
        .with("api.github.com/repos/laravel/does-not-exist", 404)
        .prevent_stray_requests();

    app.post("/repositories")
        .acting_as(&user)
        .from("/releases")
        .form([("slug", "laravel/does-not-exist")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("find that repository on GitHub.");

    Ok(())
}

#[laravel::test]
async fn repositories_are_refused_when_github_cannot_be_reached(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for failure in [client::failed_connection(), 503.into(), 403.into()] {
        let _http = client::fake()
            .with("api.github.com/repos/laravel/rust", failure)
            .prevent_stray_requests();

        app.post("/repositories")
            .acting_as(&user)
            .from("/releases")
            .form([("slug", "laravel/rust")])
            .await
            .assert_redirect_back_with_errors(&["slug"]);
    }

    app.assert_database_empty("watched_repositories").await;

    Ok(())
}

#[laravel::test(app = app_with_github_token)]
async fn the_existence_check_uses_the_configured_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let http = client::fake()
        .with("api.github.com/repos/laravel/rust", 200)
        .prevent_stray_requests();

    app.post("/repositories")
        .acting_as(&user)
        .form([("slug", "laravel/rust")])
        .await
        .assert_redirect_to("/releases");

    http.assert_sent(|request| request.has_header("authorization", "Bearer secret-token"));

    Ok(())
}

#[laravel::test]
async fn releases_from_the_last_seven_days_are_marked_new(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-18T12:00:00Z".parse::<laravel::time::Timestamp>()?);

    let releases = [
        ("owner/fresh", "2026-12-16T09:00:00Z"),
        ("owner/one-week", "2026-12-11T12:00:00Z"),
        ("owner/stale", "2026-12-11T11:59:59Z"),
    ];
    let mut http = client::fake();
    for (slug, published_at) in releases {
        create!(WatchedRepository { slug }).await?;
        http = http.with(
            &format!("api.github.com/repos/{slug}/releases/latest"),
            json!({
                "tag_name": "v1.0.0",
                "published_at": published_at,
                "html_url": format!("https://github.com/{slug}/releases/tag/v1.0.0")
            }),
        );
    }
    let _http = http.prevent_stray_requests();

    let response = app.get("/releases").await;
    let html = response.assert_ok().text();
    let row = |slug: &str| {
        let start = html
            .find(&format!(r#"href="https://github.com/{slug}""#))
            .expect("row is shown");
        let end = html[start..].find("</li>").map_or(html.len(), |end| start + end);
        html[start..end].to_string()
    };

    assert!(
        row("owner/fresh").contains(r#"class="badge-new""#),
        "a release 2 days old is new"
    );
    assert!(
        row("owner/one-week").contains(r#"class="badge-new""#),
        "a release exactly 7 days old is new"
    );
    assert!(
        !row("owner/stale").contains(r#"class="badge-new""#),
        "a release just over 7 days old isn't new"
    );
    response.assert_see(r#"datetime="2026-12-16T09:00:00Z""#);

    Ok(())
}

async fn watch_with_release_body(body: serde_json::Value) -> laravel::Result<client::HttpFake> {
    create!(WatchedRepository { slug: "laravel/rust" }).await?;

    let http = client::fake()
        .with(
            "api.github.com/repos/laravel/rust/releases/latest",
            json!({
                "tag_name": "v0.4.0",
                "published_at": "2026-12-16T09:00:00Z",
                "html_url": "https://github.com/laravel/rust/releases/tag/v0.4.0",
                "body": body
            }),
        )
        .prevent_stray_requests();

    Ok(http)
}

#[laravel::test]
async fn release_notes_are_rendered_from_markdown_in_a_collapsed_section(app: Application) -> laravel::Result<()> {
    let _http = watch_with_release_body(json!(
        "## Fixed\n\n- **Faster** startup\n- See [the docs](https://laravel.com)"
    ))
    .await?;

    let response = app.get("/releases").await;
    let html = response.assert_ok().text();

    // Checked on the raw body: `assert_see` also matches escaped text, which would hide
    // notes that were shown as literal tags instead of rendered.
    assert!(html.contains(r#"<details class="notes">"#), "notes start collapsed");
    assert!(html.contains("<summary>Release notes</summary>"));
    assert!(html.contains("<h2>Fixed</h2>"));
    assert!(html.contains("<strong>Faster</strong> startup"));
    assert!(html.contains(r#"<a href="https://laravel.com">the docs</a>"#));

    Ok(())
}

#[laravel::test]
async fn raw_html_and_script_links_in_release_notes_are_neutralised(app: Application) -> laravel::Result<()> {
    let _http = watch_with_release_body(json!(
        "<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\n[click me](javascript:alert(1))"
    ))
    .await?;

    let response = app.get("/releases").await;
    let html = response.assert_ok().text();

    assert!(html.contains(r#"<details class="notes">"#));
    assert!(!html.contains("<script>"), "raw HTML is escaped");
    assert!(!html.contains("<img src=x"), "raw HTML is escaped");
    assert!(!html.contains("href=\"javascript:"), "script links are removed");
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));

    Ok(())
}

#[laravel::test]
async fn releases_without_notes_have_no_expander(app: Application) -> laravel::Result<()> {
    for body in [json!(null), json!(""), json!("  \n ")] {
        let _http = watch_with_release_body(body).await?;

        app.get("/releases")
            .await
            .assert_ok()
            .assert_see("v0.4.0")
            .assert_dont_see("Release notes");

        laravel::cache::flush().await?;
        WatchedRepository::query().delete().await?;
    }

    Ok(())
}
