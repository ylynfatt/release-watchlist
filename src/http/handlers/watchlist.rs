use laravel::auth::Auth;
use laravel::model::create;
use laravel::prelude::*;
use laravel::task;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

use crate::github::{self, Release};
use crate::models::{User, WatchedRepository};

#[derive(Serialize)]
struct WatchlistRow {
    id: u64,
    repo: String,
    release: Option<Release>,
    is_new: bool,
    notes_html: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn index(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;
    let repos = WatchedRepository::query()
        .order_by(WatchedRepository::slug)
        .get()
        .await?;
    let new_since = laravel::now().minus(7.days()).timestamp();
    // GitHub discourages bursts of simultaneous requests, so only a few run at once.
    let rows = task::map(repos, 8, async |repo| {
        let release = match github::latest_release(&repo.slug).await {
            Ok(release) => Some(release),
            Err(error) => {
                tracing::warn!(repo = %repo.slug, error = %error, "Could not load GitHub release");
                None
            }
        };

        let is_new = release
            .as_ref()
            .is_some_and(|release| release.published_at >= new_since);

        let notes_html = release.as_ref().and_then(Release::notes_html);

        Ok::<_, laravel::Error>(WatchlistRow {
            id: repo.id,
            repo: repo.slug,
            release,
            is_new,
            notes_html,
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
    let already_watched = WatchedRepository::query()
        .filter(WatchedRepository::slug.eq(&input.slug))
        .exists()
        .await?;

    if already_watched {
        return Ok(Redirect::to("/releases").with("info", format!("You're already watching {}.", input.slug)));
    }

    let status = github::get(&format!("/repos/{}", input.slug))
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
    laravel::cache::forget(&github::release_cache_key(&repository.slug)).await?;
    repository.delete().await?;

    Ok(Redirect::to("/releases"))
}
