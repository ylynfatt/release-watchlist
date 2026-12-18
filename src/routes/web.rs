use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{feed, session, watchlist, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/releases", watchlist::index);
    route.get("/releases.atom", feed::index);
    route.get("/repositories/{watched_repository}", watchlist::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/repositories", watchlist::store);
        route.delete("/repositories/{watched_repository}", watchlist::destroy);
        route.post("/logout", session::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
