use std::cmp::Reverse;

use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::url;
use laravel::view::View;
use serde::Serialize;

use crate::github::{self, Release};
use crate::models::WatchedRepository;

#[derive(Serialize)]
struct Entry {
    repo: String,
    owner: String,
    release: Release,
    notes_html: Option<String>,
}

/// An Atom feed of each watched repository's latest release, newest first.
pub async fn index() -> laravel::Result<View> {
    let repos = WatchedRepository::all().await?;
    let releases = github::latest_releases(&repos).await?;

    let mut entries: Vec<Entry> = repos
        .into_iter()
        .zip(releases)
        .filter_map(|(repo, release)| {
            let release = release?;
            Some(Entry {
                owner: repo.slug.split('/').next().unwrap_or_default().to_string(),
                notes_html: release.notes_html(),
                repo: repo.slug,
                release,
            })
        })
        .collect();
    entries.sort_by_key(|entry| Reverse(entry.release.published_at));

    let updated: Timestamp = entries
        .first()
        .map_or_else(|| laravel::now().timestamp(), |entry| entry.release.published_at);

    Ok(view(
        "feed",
        data! {
            entries,
            updated,
            feed_url => url::to("/releases.atom"),
            page_url => url::to("/releases"),
        },
    )
    .with_header("content-type", "application/atom+xml; charset=utf-8"))
}
