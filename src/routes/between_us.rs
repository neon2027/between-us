use laravel::prelude::*;

use crate::http::handlers::guide;

pub fn routes(route: &mut Router) {
    route.get("/guide/download", guide::show);
}
