use laravel::http::client;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::services::GitHub;

#[derive(Deserialize, Serialize)]
pub struct Release {
    pub tag_name: String,
    pub published_at: String,
    pub html_url: String,
}

pub async fn fetch_release(github: &GitHub, repo: &str) -> laravel::Result<Release> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let mut request = client::get(url)
        .accept("application/vnd.github+json")
        .timeout(3.seconds());

    if let Some(token) = github.token.as_deref().filter(|token| !token.is_empty()) {
        request = request.token(token);
    }

    Ok(request.ensure_successful().await?.json()?)
}
