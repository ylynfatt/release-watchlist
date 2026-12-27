use laravel::model::update;
use laravel::notification;

use crate::github::{self, Release};
use crate::models::{User, WatchedRepository};
use crate::notifications::NewRelease;

/// Emails every user about each watched repository's new releases.
///
/// A repository's first check only records its current tag, so adding a repository
/// doesn't announce a release that was already out.
pub async fn notify_new_releases() -> laravel::Result<()> {
    let repositories = WatchedRepository::all().await?;
    let users = User::all().await?;

    for mut repository in repositories {
        let releases = match github::recent_releases(&repository.slug).await {
            Ok(releases) => releases,
            Err(error) => {
                tracing::warn!(repo = %repository.slug, error = %error, "Could not check for new releases");
                continue;
            }
        };

        let unannounced = unannounced(releases, repository.last_notified_tag.as_deref());
        let Some(latest) = unannounced.last() else {
            continue;
        };
        let latest_tag = latest.tag_name.clone();

        if repository.last_notified_tag.is_some() && !users.is_empty() {
            for release in unannounced {
                notification::to(&users)
                    .queue(NewRelease {
                        repo: repository.slug.clone(),
                        release,
                    })
                    .await?;
            }
        }

        update!(repository {
            last_notified_tag: Some(latest_tag)
        })
        .await?;
    }

    Ok(())
}

/// The stable releases published after `last_notified_tag`, oldest first.
///
/// When that tag is no longer among the recent releases, such as after it was deleted
/// or more releases came out than GitHub returned, only the newest release counts,
/// rather than announcing a backlog of old ones.
fn unannounced(releases: Vec<Release>, last_notified_tag: Option<&str>) -> Vec<Release> {
    let mut stable: Vec<Release> = releases
        .into_iter()
        .filter(|release| !release.prerelease && !release.draft)
        .collect();

    match stable
        .iter()
        .position(|release| Some(release.tag_name.as_str()) == last_notified_tag)
    {
        Some(announced) => stable.truncate(announced),
        None => stable.truncate(1),
    }

    stable.reverse();
    stable
}
