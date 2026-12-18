use laravel::model::update;
use laravel::notification;

use crate::github;
use crate::models::{User, WatchedRepository};
use crate::notifications::NewRelease;

/// Emails every user about each watched repository's new release.
///
/// A repository's first check only records its current tag, so adding a repository
/// doesn't announce a release that was already out.
pub async fn notify_new_releases() -> laravel::Result<()> {
    let repositories = WatchedRepository::all().await?;
    let users = User::all().await?;

    for mut repository in repositories {
        let release = match github::latest_release(&repository.slug).await {
            Ok(release) => release,
            Err(error) => {
                tracing::warn!(repo = %repository.slug, error = %error, "Could not check for a new release");
                continue;
            }
        };

        if repository.last_notified_tag.as_deref() == Some(release.tag_name.as_str()) {
            continue;
        }

        if repository.last_notified_tag.is_some() && !users.is_empty() {
            notification::to(&users)
                .queue(NewRelease {
                    repo: repository.slug.clone(),
                    release: release.clone(),
                })
                .await?;
        }

        update!(repository {
            last_notified_tag: Some(release.tag_name)
        })
        .await?;
    }

    Ok(())
}
