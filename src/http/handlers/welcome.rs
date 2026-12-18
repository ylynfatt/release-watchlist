use std::cmp::Reverse;

use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::github::{self, Release};
use crate::models::{User, WatchedRepository};

#[derive(Serialize)]
struct LatestRelease {
    id: u64,
    repo: String,
    release: Release,
    is_new: bool,
}

pub async fn show(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;
    let repos = WatchedRepository::all().await?;
    let repo_count = repos.len();
    let releases = github::latest_releases(&repos).await?;
    let new_since = laravel::now().minus(7.days()).timestamp();

    let mut latest: Vec<LatestRelease> = repos
        .into_iter()
        .zip(releases)
        .filter_map(|(repo, release)| {
            let release = release?;
            Some(LatestRelease {
                id: repo.id,
                repo: repo.slug,
                is_new: release.published_at >= new_since,
                release,
            })
        })
        .collect();
    latest.sort_by_key(|entry| Reverse(entry.release.published_at));
    latest.truncate(3);

    Ok(view("home", data! { repo_count, latest, user }))
}

// pub async fn hello() -> Page {

// }
