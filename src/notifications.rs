use laravel::mail::Mailable;
use laravel::notification;

use crate::github::Release;
use crate::models::User;

pub struct NewRelease {
    pub repo: String,
    pub release: Release,
}

#[notification]
impl NewRelease {
    fn mail(&self, user: &User) -> impl Mailable {
        NewReleaseEmail {
            name: user.name.clone(),
            repo: self.repo.clone(),
            tag: self.release.tag_name.clone(),
            url: self.release.html_url.clone(),
        }
    }
}

#[derive(Mailable)]
#[mail(subject = "{repo} {tag} is out")]
pub struct NewReleaseEmail {
    pub name: String,
    pub repo: String,
    pub tag: String,
    pub url: String,
}
