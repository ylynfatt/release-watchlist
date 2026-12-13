use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::http::handlers::watchlist;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/releases", watchlist::index);

    route.fallback(async || laravel::abort(404));
}
