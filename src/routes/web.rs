use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    account, admin, authors, chapters, editorial, genres, registrations, sessions, stories, welcome,
};

use crate::http::middleware::require_admin;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/truyen", stories::index);
    route.get("/truyen/{slug}", stories::show);
    route.get("/truyen/{slug}/chuong/{chapter_slug}", chapters::show);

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
        route.middleware(require_admin).group(|route| {
            route.get("/admin", admin::show);
            route.post("/admin/tac-gia", authors::store);
            route.post("/admin/the-loai", genres::store);
            route.post("/admin/truyen", editorial::stories::store);
            route.get("/admin/truyen/{story}", editorial::stories::edit);
            route.put("/admin/truyen/{story}", editorial::stories::update);
            route.post("/admin/truyen/{story}/chuong", editorial::chapters::store);
            route.get("/admin/chuong/{chapter}", editorial::chapters::edit);
            route.put("/admin/chuong/{chapter}", editorial::chapters::update);
        });
        route.get("/tai-khoan", account::show);
        route.post("/dang-xuat", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
