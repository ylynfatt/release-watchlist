use app::models::WatchedRepository;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

fn release(slug: &str, tag: &str, published_at: &str, body: Option<&str>) -> serde_json::Value {
    json!({
        "tag_name": tag,
        "published_at": published_at,
        "html_url": format!("https://github.com/{slug}/releases/tag/{tag}"),
        "body": body,
    })
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text.find(start).expect("start marker") + start.len();
    let to = from + text[from..].find(end).expect("end marker");
    &text[from..to]
}

#[laravel::test]
async fn the_feed_lists_each_latest_release_newest_first(app: Application) -> laravel::Result<()> {
    for slug in [
        "laravel/rust",
        "spatie/laravel-permission-rust",
        "harris21/laravel-fuse-rust",
        "owner/broken",
    ] {
        create!(WatchedRepository { slug }).await?;
    }
    let _http = client::fake()
        .with(
            "api.github.com/repos/laravel/rust/releases/latest",
            release(
                "laravel/rust",
                "v0.4.0",
                "2026-12-16T09:00:00Z",
                Some("**Faster** & <smaller>"),
            ),
        )
        .with(
            "api.github.com/repos/spatie/laravel-permission-rust/releases/latest",
            release("spatie/laravel-permission-rust", "v0.1.3", "2026-12-04T16:31:39Z", None),
        )
        .with(
            "api.github.com/repos/harris21/laravel-fuse-rust/releases/latest",
            release("harris21/laravel-fuse-rust", "v0.3.1", "2026-12-17T08:00:00Z", None),
        )
        .with("api.github.com/repos/owner/broken/releases/latest", 503)
        .prevent_stray_requests();

    let response = app.get("/releases.atom").await;
    response
        .assert_ok()
        .assert_header("content-type", "application/atom+xml; charset=utf-8");
    let xml = response.text();

    assert!(xml.starts_with(r#"<?xml version="1.0" encoding="utf-8"?>"#));
    assert!(xml.contains(r#"<feed xmlns="http://www.w3.org/2005/Atom">"#));
    // The host comes from APP_URL, which differs between machines, so only its shape is checked.
    let feed_id = between(&xml, "<id>", "</id>");
    assert!(
        feed_id.starts_with("http") && feed_id.ends_with("/releases.atom"),
        "the feed's id is its absolute URL, got {feed_id}"
    );
    assert!(xml.contains(&format!(
        r#"<link rel="self" type="application/atom+xml" href="{feed_id}"/>"#
    )));
    assert!(
        xml.contains("<updated>2026-12-17T08:00:00Z</updated>"),
        "the feed is as fresh as its newest entry"
    );

    let fuse = xml
        .find("<title>harris21/laravel-fuse-rust v0.3.1</title>")
        .expect("fuse entry");
    let rust = xml.find("<title>laravel/rust v0.4.0</title>").expect("rust entry");
    let permission = xml
        .find("<title>spatie/laravel-permission-rust v0.1.3</title>")
        .expect("permission entry");
    assert!(fuse < rust && rust < permission, "entries are newest first");
    assert_eq!(
        xml.matches("<entry>").count(),
        3,
        "a repository whose release couldn't load is left out"
    );

    assert!(xml.contains("<id>https://github.com/laravel/rust/releases/tag/v0.4.0</id>"));
    assert!(xml.contains(
        r#"<link rel="alternate" type="text/html" href="https://github.com/laravel/rust/releases/tag/v0.4.0"/>"#
    ));
    assert!(xml.contains("<name>laravel</name>"));
    assert!(
        xml.contains(r#"<content type="html">&lt;p&gt;&lt;strong&gt;Faster&lt;/strong&gt; &amp;amp; &amp;lt;smaller&amp;gt;&lt;/p&gt;"#),
        "notes are HTML, escaped once for XML, with their own raw HTML already escaped"
    );
    assert_eq!(
        xml.matches("<content").count(),
        1,
        "entries without notes have no content"
    );

    Ok(())
}

#[laravel::test]
async fn an_empty_watchlist_still_produces_a_valid_feed(app: Application) {
    let _http = client::fake().prevent_stray_requests();

    let response = app.get("/releases.atom").await;
    let xml = response.assert_ok().text();

    assert!(xml.contains("<updated>"), "Atom requires the feed's updated date");
    assert!(!xml.contains("<entry>"));
}

#[laravel::test]
async fn the_watchlist_page_links_to_the_feed(app: Application) {
    let _http = client::fake().prevent_stray_requests();

    let html = app.get("/releases").await.assert_ok().text();

    assert!(html.contains(
        r#"<link rel="alternate" type="application/atom+xml" title="Release Watchlist" href="/releases.atom">"#
    ));
    assert!(html.contains(r#"<a href="/releases.atom">Atom feed</a>"#));
}
