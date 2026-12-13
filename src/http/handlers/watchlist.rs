use laravel::http::client;
use laravel::prelude::*;
use laravel::view::View;
use serde::{Deserialize, Serialize};

const REPOS: [&str; 3] = [
    "laravel/rust",
    "spatie/laravel-permission-rust",
    "harris21/laravel-fuse-rust",
];

#[derive(Deserialize, Serialize)]
struct Release {
    tag_name: String,
    published_at: String,
    html_url: String,
}

#[derive(Serialize)]
struct WatchlistRow {
    repo: &'static str,
    release: Option<Release>,
}

async fn latest_release(repo: &str) -> laravel::Result<Release> {
    let key = format!("watchlist:release:{repo}");

    laravel::cache::remember(&key, 5.minutes(), async || {
        let url = format!("https://api.github.com/repos/{repo}/releases/latest");
        let release = client::get(url)
            .accept("application/vnd.github+json")
            .timeout(3.seconds())
            .ensure_successful()
            .await?
            .json()?;

        Ok(release)
    })
    .await
}

pub async fn index() -> View {
    let mut rows = Vec::new();

    for repo in REPOS {
        let release = match latest_release(repo).await {
            Ok(release) => Some(release),
            Err(error) => {
                tracing::warn!(repo, error = %error, "Could not load GitHub release");
                None
            }
        };
        rows.push(WatchlistRow { repo, release });
    }

    view("release-watchlist", data! { rows })
}