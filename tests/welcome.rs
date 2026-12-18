use app::models::{User, WatchedRepository};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_renders(app: Application) {
    let _http = client::fake().prevent_stray_requests();

    let html = app.get("/").await.assert_ok().text();

    assert!(html.contains("<h1>Laravel for Rust</h1>"));
    assert!(html.contains(r#"<a class="button" href="/releases">View the watchlist</a>"#));
    assert!(html.contains(r#"<a class="button secondary" href="/releases.atom">Atom feed</a>"#));
    assert!(html.contains(r#"<a href="/login">Sign in</a>"#));
}

#[laravel::test]
async fn the_home_page_shows_the_three_newest_releases(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-18T12:00:00Z".parse::<laravel::time::Timestamp>()?);

    let releases = [
        ("laravel/rust", "v0.4.0", "2026-12-16T16:15:08Z"),
        ("laravel/ai", "v1.6.0", "2026-12-08T16:29:26Z"),
        ("harris21/laravel-fuse-rust", "v0.3.1", "2026-12-16T17:27:20Z"),
        ("spatie/laravel-permission-rust", "v0.1.3", "2026-12-04T16:31:39Z"),
    ];
    let mut http = client::fake();
    for (slug, tag, published_at) in releases {
        create!(WatchedRepository { slug }).await?;
        http = http.with(
            &format!("api.github.com/repos/{slug}/releases/latest"),
            json!({
                "tag_name": tag,
                "published_at": published_at,
                "html_url": format!("https://github.com/{slug}/releases/tag/{tag}")
            }),
        );
    }
    let _http = http.prevent_stray_requests();
    let rust = WatchedRepository::query()
        .filter(WatchedRepository::slug.eq("laravel/rust"))
        .first()
        .await?
        .expect("laravel/rust is watched");

    let response = app.get("/").await;
    let html = response.assert_ok().text();

    response.assert_see_in_order(&[
        "Repositories watched",
        "4",
        "Latest releases",
        "harris21/laravel-fuse-rust",
        "laravel/rust",
        "laravel/ai",
    ]);
    assert!(
        !html.contains("spatie/laravel-permission-rust"),
        "only the three newest are shown"
    );
    assert!(html.contains(&format!(r#"<a href="/repositories/{}">laravel/rust</a>"#, rust.id)));
    assert!(html.contains(r#"href="https://github.com/laravel/rust/releases/tag/v0.4.0""#));
    assert_eq!(
        html.matches(r#"class="badge-new""#).count(),
        2,
        "the two releases from Dec 16 are new"
    );

    Ok(())
}

#[laravel::test]
async fn the_home_page_explains_an_empty_watchlist(app: Application) -> laravel::Result<()> {
    let _http = client::fake().prevent_stray_requests();
    let user = User::factory().create().await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see("Nothing is being watched yet.")
        .assert_dont_see("Add a repository");

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Add a repository")
        .assert_see("Sign out");

    Ok(())
}

#[laravel::test]
async fn the_home_page_says_when_github_cannot_be_reached(app: Application) -> laravel::Result<()> {
    create!(WatchedRepository { slug: "laravel/rust" }).await?;
    let _http = client::fake()
        .with("api.github.com/repos/laravel/rust/releases/latest", 503)
        .prevent_stray_requests();

    app.get("/").await.assert_ok().assert_see("load the latest releases");

    Ok(())
}
