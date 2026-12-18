use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    account, call_ice_servers, call_minutes, calls, home, pricing, sessions, social, test_plans, test_sessions,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/pricing", pricing::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login/test", test_sessions::store);
        route.get("/auth/{provider}/redirect", social::redirect);
        route.get("/auth/{provider}/callback", social::callback);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/account", account::show);
        route.put("/account/plan", test_plans::update);
        route.post("/calls", calls::store);
        route.get("/calls/{call}", calls::show);
        route.post("/calls/{call}/minutes", call_minutes::store);
        route.post("/calls/{call}/ice-servers", call_ice_servers::store);
        route.post("/logout", sessions::destroy);
    });
}
