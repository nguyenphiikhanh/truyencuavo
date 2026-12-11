use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgType};
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, ensure_current_session};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_head(|head, _| {
            head.defaults(
                Head::new()
                    .title("Vị Cam Quýt")
                    .title_template("%s · Vị Cam Quýt")
                    .description(
                        "Đọc truyện chữ tiếng Việt trên Vị Cam Quýt, tìm truyện theo thể loại và theo dõi chương mới.",
                    )
                    .og_type(OgType::Website)
                    .og_site_name("Vị Cam Quýt")
                    .og_locale("vi_VN"),
            );
            head.errors(Head::new().hidden_from_robots());
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(ensure_current_session)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
