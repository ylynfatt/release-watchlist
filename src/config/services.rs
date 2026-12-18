use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct GitHub {
    /// Raises GitHub's API rate limit from 60 to 5,000 requests an hour.
    #[env("GITHUB_TOKEN")]
    pub token: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct ReleaseAlerts {
    #[env("WATCHLIST_ALERT_EMAIL")]
    pub email: Option<String>,
}
