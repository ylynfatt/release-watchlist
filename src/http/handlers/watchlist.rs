use laravel::auth::Auth;
use laravel::config::Section;
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::config::services::GitHub;
use crate::github::{self, Release};
use crate::models::{User, WatchedRepository};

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
    laravel::cache::remember(&release_cache_key(repo), 5.minutes(), async || {
        github::fetch_release(github, repo).await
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
    let mut rows = Vec::new();

    for repo in repos {
        let release = match latest_release(&github, &repo.slug).await {
            Ok(release) => Some(release),
            Err(error) => {
                tracing::warn!(repo = %repo.slug, error = %error, "Could not load GitHub release");
                None
            }
        };
        rows.push(WatchlistRow {
            id: repo.id,
            repo: repo.slug,
            release,
        });
    }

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
