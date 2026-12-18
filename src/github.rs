use laravel::http::client::{self, PendingRequest};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::config::services::GitHub;

#[derive(Clone, Deserialize, Serialize)]
pub struct Release {
    pub tag_name: String,
    pub published_at: Timestamp,
    pub html_url: String,
}

/// A GET request to GitHub's API, authenticated with `GITHUB_TOKEN` when it's set.
pub fn get(path: &str) -> PendingRequest {
    let request = client::get(format!("https://api.github.com{path}"))
        .accept("application/vnd.github+json")
        .timeout(3.seconds());

    let config = laravel::config();
    match config
        .section::<GitHub>()
        .token
        .as_deref()
        .filter(|token| !token.is_empty())
    {
        Some(token) => request.token(token),
        None => request,
    }
}

pub fn release_cache_key(repo: &str) -> String {
    format!("watchlist:release:{repo}")
}

/// The repository's latest release, cached for 5 minutes.
pub async fn latest_release(repo: &str) -> laravel::Result<Release> {
    laravel::cache::remember(&release_cache_key(repo), 5.minutes(), async || {
        let release = get(&format!("/repos/{repo}/releases/latest"))
            .ensure_successful()
            .await?
            .json()?;

        Ok(release)
    })
    .await
}
