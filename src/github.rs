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
    /// The release notes, in GitHub-flavoured Markdown.
    #[serde(default)]
    pub body: Option<String>,
}

impl Release {
    /// The release notes as HTML, or `None` when there are none.
    ///
    /// Raw HTML in the notes is escaped and unsafe link protocols such as
    /// `javascript:` are removed, so the result is safe to put in a page.
    pub fn notes_html(&self) -> Option<String> {
        let body = self.body.as_deref().filter(|body| !body.trim().is_empty())?;

        markdown::to_html_with_options(body, &markdown::Options::gfm()).ok()
    }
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
