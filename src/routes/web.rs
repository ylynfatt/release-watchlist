use laravel::prelude::*;

use crate::http::handlers::watchlist;
use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/releases", watchlist::index);
    route.post("/repositories", watchlist::store);
    route.delete("/repositories/{watched_repository}", watchlist::destroy);

    route.fallback(async || laravel::abort(404));
}
