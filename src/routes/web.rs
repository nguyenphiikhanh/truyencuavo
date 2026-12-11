use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    account, admin, authors, chapter_comments, chapters, comment_reports, content_reports, editorial, genres,
    reading_progress, registrations, sessions, stories, story_follows, story_rankings, story_ratings, welcome,
};

use crate::http::middleware::require_admin;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/xep-hang", story_rankings::index);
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
            route.get("/admin/noi-bat", editorial::story_features::index);
            route.put("/admin/noi-bat/{story}", editorial::story_features::update);
            route.get("/admin/tai-khoan", editorial::users::index);
            route.put("/admin/tai-khoan/{id}", editorial::users::update);
            route.get("/admin/binh-luan", editorial::chapter_comments::index);
            route.put("/admin/binh-luan/{id}", editorial::chapter_comments::update);
            route.get("/admin/nhat-ky", editorial::admin_audit_logs::index);
            route.get("/admin/bao-loi", editorial::content_reports::index);
            route.put("/admin/bao-loi/{id}", editorial::content_reports::update);
            route.post("/admin/tac-gia", authors::store);
            route.post("/admin/the-loai", genres::store);
            route.post("/admin/truyen", editorial::stories::store);
            route.get("/admin/truyen/{story}", editorial::stories::edit);
            route.put("/admin/truyen/{story}", editorial::stories::update);
            route.post("/admin/truyen/{story}/chuong", editorial::chapters::store);
            route.get("/admin/chuong/{chapter}", editorial::chapters::edit);
            route.put("/admin/chuong/{chapter}", editorial::chapters::update);
        });
        route
            .post("/truyen/{slug}/bao-loi", content_reports::store)
            .middleware(Throttle::per_minute(5).bucket("content-reports"));
        route.get(
            "/truyen/{slug}/chuong/{chapter_slug}/binh-luan",
            chapter_comments::create,
        );
        route
            .post(
                "/truyen/{slug}/chuong/{chapter_slug}/binh-luan",
                chapter_comments::store,
            )
            .middleware(Throttle::per_minute(10).bucket("chapter-comments"));
        route
            .post("/binh-luan/{id}/bao-cao", comment_reports::store)
            .middleware(Throttle::per_minute(5).bucket("comment-reports"));
        route
            .post("/truyen/{slug}/danh-gia", story_ratings::store)
            .middleware(Throttle::per_minute(10).bucket("story-ratings"));
        route.get("/tu-truyen", story_follows::index);
        route.get("/lich-su", reading_progress::index);
        route.post("/truyen/{slug}/theo-doi", story_follows::store);
        route.delete("/truyen/{slug}/theo-doi", story_follows::destroy);
        route.post("/truyen/{slug}/chuong/{chapter_slug}/tien-do", reading_progress::store);
        route.get("/tai-khoan", account::show);
        route.post("/dang-xuat", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
