use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::dashboard::{post_expansions, post_publications};
use crate::http::handlers::feeds::{journal, llms, llms_full, rss, sitemaps};
use crate::http::handlers::settings::passwords;
use crate::http::handlers::{dashboard, faqs, posts, sessions, tags, uploads};

pub fn routes(route: &mut Router) {
    for host in ["dailyai.studio", "www.dailyai.studio"] {
        route.domain(host).group(|route| {
            route.permanent_redirect("/", "https://chat.dailyai.studio/");
            route.permanent_redirect("/{*path}", "https://chat.dailyai.studio/{*path}");
        });
    }

    route.get("/", posts::index);
    route.get("/posts/{post}", posts::show);
    route.get("/tags/{tag:slug}", tags::show);
    route.get("/faq", faqs::index);
    route.inertia("/about", "About");
    route.permanent_redirect("/journal", "/");
    route.permanent_redirect("/styleguide", "/");

    route.get("/rss.xml", rss::index);
    route.get("/llms.txt", llms::index);
    route.get("/llms-full.txt", llms_full::index);
    route.get("/journal.md", journal::index);
    route.get("/sitemap-index.xml", sitemaps::index);
    route.get("/sitemap-0.xml", sitemaps::show);
    route.permanent_redirect("/sitemap.xml", "/sitemap-index.xml");
    route.get("/uploads/{file}", uploads::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/dashboard/posts", dashboard::posts::index);
        route.get("/dashboard/posts/create", dashboard::posts::create);
        route.post("/dashboard/posts", dashboard::posts::store);
        route.get("/dashboard/posts/{post}/edit", dashboard::posts::edit);
        route.put("/dashboard/posts/{post}", dashboard::posts::update);
        route.delete("/dashboard/posts/{post}", dashboard::posts::destroy);

        route.post("/dashboard/posts/{post}/publication", post_publications::store);
        route.delete("/dashboard/posts/{post}/publication", post_publications::destroy);
        route.post("/dashboard/posts/{post}/expansion", post_expansions::store);

        route.post("/dashboard/uploads", uploads::store);

        route.get("/settings/password", passwords::edit);
        route.put("/settings/password", passwords::update);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
