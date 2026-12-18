use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("watched_repositories", |table| {
            table.string("last_notified_tag").nullable();
        })
        .await
}
