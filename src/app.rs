use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::services::Ai;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;
use crate::services::ai;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            app.singleton_as(async |app| ai::for_provider(app.config().section::<Ai>()));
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
            // Railway's edge proxy is the only way in, so trust whichever proxy calls us...
            middleware.trust_proxies(["*"]);
            middleware.trust_hosts([
                "chat.dailyai.studio",
                "dailyai.studio",
                "www.dailyai.studio",
                "web-production-27d3a2f2.up.railway.app",
            ]);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
