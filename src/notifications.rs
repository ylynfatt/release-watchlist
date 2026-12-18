use laravel::mail::Message;
use laravel::notification;

use crate::models::User;

pub struct NewRelease {
    pub repo: String,
    pub tag: String,
    pub url: String,
}

#[notification]
impl NewRelease {
    fn mail(&self, _user: &User) -> Message {
        Message::new()
            .subject(format!("{} {} is out", self.repo, self.tag))
            .text(format!("View the release on GitHub: {}", self.url))
    }
}
