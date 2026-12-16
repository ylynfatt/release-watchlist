use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct WatchedRepository {
    pub id: u64,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
