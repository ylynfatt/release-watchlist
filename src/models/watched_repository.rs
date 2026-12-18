use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct WatchedRepository {
    pub id: u64,
    pub slug: String,
    /// The release tag users were last emailed about; `None` until the first check.
    pub last_notified_tag: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
