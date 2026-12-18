use laravel::console::{Console, command};
use laravel::model::update;
use laravel::notification;

use crate::config::services::{GitHub, ReleaseAlerts};
use crate::github;
use crate::models::{User, WatchedRepository};
use crate::notifications::NewRelease;

#[command("watchlist:check-releases")]
pub async fn check_releases(console: &mut Console) -> laravel::Result<u8> {
    let config = laravel::config();
    let Some(email) = config.section::<ReleaseAlerts>().email.as_deref() else {
        console.error("Set WATCHLIST_ALERT_EMAIL in .env.");
        return Ok(1);
    };
    let email = email.trim().to_lowercase();
    let Some(user) = User::query().filter(User::email.eq(&email)).first().await? else {
        console.error("Create a watchlist user with the configured email address.");
        return Ok(1);
    };
    let github = config.section::<GitHub>();

    for mut repository in WatchedRepository::all().await? {
        let release = match github::fetch_release(github, &repository.slug).await {
            Ok(release) => release,
            Err(error) => {
                tracing::warn!(repo = %repository.slug, %error, "Could not check GitHub releases");
                continue;
            }
        };

        match repository.last_seen_tag.as_deref() {
            Some(tag) if tag == release.tag_name => continue,
            Some(_) => {
                let alert = NewRelease {
                    repo: repository.slug.clone(),
                    tag: release.tag_name.clone(),
                    url: release.html_url,
                };
                if let Err(error) = notification::to(&user).send(alert).await {
                    tracing::warn!(repo = %repository.slug, %error, "Could not send release alert");
                    continue;
                }
            }
            None => {}
        }

        update!(repository {
            last_seen_tag: Some(release.tag_name)
        })
        .await?;
    }

    Ok(0)
}
