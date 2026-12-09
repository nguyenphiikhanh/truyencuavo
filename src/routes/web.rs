use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{account, admin, registrations, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/dang-ky", registrations::create);
        route
            .post("/dang-ky", registrations::store)
            .middleware(Throttle::per_minute(5).bucket("registrations"));
        route.get("/dang-nhap", sessions::create);
        route
            .post("/dang-nhap", sessions::store)
            .middleware(Throttle::per_minute(10).bucket("logins"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/admin", admin::show);
        route.get("/tai-khoan", account::show);
        route.post("/dang-xuat", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
