use laravel::auth::Auth;
use laravel::config::Section;
use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::task;
use laravel::view::View;
use serde::{Deserialize, Serialize};

use crate::config::services::GitHub;
use crate::models::{User, WatchedRepository};

#[derive(Deserialize, Serialize)]
struct Release {
    tag_name: String,
    published_at: String,
    html_url: String,
}

#[derive(Serialize)]
struct WatchlistRow {
    id: u64,
    repo: String,
    release: Option<Release>,
}

fn release_cache_key(repo: &str) -> String {
    format!("watchlist:release:{repo}")
}

async fn latest_release(github: &GitHub, repo: &str) -> laravel::Result<Release> {
    let key = release_cache_key(repo);

    laravel::cache::remember(&key, 5.minutes(), async || {
        let url = format!("https://api.github.com/repos/{repo}/releases/latest");
        let mut request = client::get(url)
            .accept("application/vnd.github+json")
            .timeout(3.seconds())
            .ensure_successful();

        if let Some(token) = github.token.as_deref().filter(|token| !token.is_empty()) {
            request = request.token(token);
        }

        let release = request.await?.json()?;

        Ok(release)
    })
    .await
}

#[laravel::auth::page(home)]
pub async fn index(auth: Auth<User>, github: Section<GitHub>) -> laravel::Result<View> {
    let user = auth.user().await?;
    let repos = WatchedRepository::query()
        .order_by(WatchedRepository::slug)
        .get()
        .await?;
    // GitHub discourages bursts of simultaneous requests, so only a few run at once.
    let rows = task::map(repos, 8, async |repo| {
        let release = match latest_release(&github, &repo.slug).await {
            Ok(release) => Some(release),
            Err(error) => {
                tracing::warn!(repo = %repo.slug, error = %error, "Could not load GitHub release");
                None
            }
        };

        Ok::<_, laravel::Error>(WatchlistRow {
            id: repo.id,
            repo: repo.slug,
            release,
        })
    })
    .await?;

    Ok(view("release-watchlist", data! { rows, user }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRepository {
    #[transform(lowercase)]
    #[validate(required, regex(r"\A[a-z0-9-]{1,39}/[a-z0-9_.-]{1,100}\z"), not_regex(r"/\.{1,2}\z"))]
    slug: String,
}

pub async fn store(Valid(input): Valid<StoreRepository>) -> laravel::Result<Redirect> {
    WatchedRepository::first_or_create(
        WatchedRepository::slug.eq(input.slug),
        create!(WatchedRepository { .. }),
    )
    .await?;

    Ok(Redirect::to("/releases"))
}

pub async fn destroy(repository: WatchedRepository) -> laravel::Result<Redirect> {
    laravel::cache::forget(&release_cache_key(&repository.slug)).await?;
    repository.delete().await?;

    Ok(Redirect::to("/releases"))
}
