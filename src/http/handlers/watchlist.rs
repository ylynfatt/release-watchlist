use laravel::auth::Auth;
use laravel::config::Section;
use laravel::http::client::{self, PendingRequest};
use laravel::model::create;
use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use laravel::view::View;
use serde::{Deserialize, Serialize};

use crate::config::services::GitHub;
use crate::models::{User, WatchedRepository};

#[derive(Deserialize, Serialize)]
struct Release {
    tag_name: String,
    published_at: Timestamp,
    html_url: String,
}

#[derive(Serialize)]
struct WatchlistRow {
    id: u64,
    repo: String,
    release: Option<Release>,
    is_new: bool,
}

fn release_cache_key(repo: &str) -> String {
    format!("watchlist:release:{repo}")
}

fn github_get(github: &GitHub, path: &str) -> PendingRequest {
    let request = client::get(format!("https://api.github.com{path}"))
        .accept("application/vnd.github+json")
        .timeout(3.seconds());

    match github.token.as_deref().filter(|token| !token.is_empty()) {
        Some(token) => request.token(token),
        None => request,
    }
}

async fn latest_release(github: &GitHub, repo: &str) -> laravel::Result<Release> {
    let key = release_cache_key(repo);

    laravel::cache::remember(&key, 5.minutes(), async || {
        let release = github_get(github, &format!("/repos/{repo}/releases/latest"))
            .ensure_successful()
            .await?
            .json()?;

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
    let new_since = laravel::now().minus(7.days()).timestamp();
    // GitHub discourages bursts of simultaneous requests, so only a few run at once.
    let rows = task::map(repos, 8, async |repo| {
        let release = match latest_release(&github, &repo.slug).await {
            Ok(release) => Some(release),
            Err(error) => {
                tracing::warn!(repo = %repo.slug, error = %error, "Could not load GitHub release");
                None
            }
        };

        let is_new = release
            .as_ref()
            .is_some_and(|release| release.published_at >= new_since);

        Ok::<_, laravel::Error>(WatchlistRow {
            id: repo.id,
            repo: repo.slug,
            release,
            is_new,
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

pub async fn store(github: Section<GitHub>, Valid(input): Valid<StoreRepository>) -> laravel::Result<Redirect> {
    let already_watched = WatchedRepository::query()
        .filter(WatchedRepository::slug.eq(&input.slug))
        .exists()
        .await?;

    if already_watched {
        return Ok(Redirect::to("/releases").with("info", format!("You're already watching {}.", input.slug)));
    }

    let status = github_get(&github, &format!("/repos/{}", input.slug))
        .await
        .map(|response| response.status());

    match status {
        Ok(status) if status.is_success() => {}
        Ok(status) if status == 404 => {
            invalid!(slug => "We couldn't find that repository on GitHub.");
        }
        outcome => {
            // Refusing beats saving a repository we couldn't verify; the user can simply retry.
            tracing::warn!(repo = %input.slug, ?outcome, "Could not check repository on GitHub");
            invalid!(slug => "We couldn't reach GitHub to check that repository. Try again in a moment.");
        }
    }

    WatchedRepository::first_or_create(
        WatchedRepository::slug.eq(&input.slug),
        create!(WatchedRepository { .. }),
    )
    .await?;

    Ok(Redirect::to("/releases").with("success", format!("Now watching {}.", input.slug)))
}

pub async fn destroy(repository: WatchedRepository) -> laravel::Result<Redirect> {
    laravel::cache::forget(&release_cache_key(&repository.slug)).await?;
    repository.delete().await?;

    Ok(Redirect::to("/releases"))
}
