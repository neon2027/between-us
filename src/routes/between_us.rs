use laravel::prelude::*;

use crate::http::handlers::{guide, home};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/guide/download", guide::show);
}
