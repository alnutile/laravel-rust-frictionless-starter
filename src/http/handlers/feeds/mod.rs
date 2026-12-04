pub mod journal;
pub mod llms;
pub mod llms_full;
pub mod rss;
pub mod sitemaps;

use laravel::prelude::*;

use crate::models::Post;

const SITE_DESCRIPTION: &str = "Practical writing on AI, no-code, and automation — how everyday people and businesses can start using AI today, for the rest of us.";

async fn published_posts() -> laravel::Result<Vec<Post>> {
    Post::query()
        .filter(Post::is_published())
        .with(Post::tags)
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .get()
        .await
}

fn post_url(post: &Post) -> String {
    laravel::url::to(&format!("/posts/{}", post.slug))
}

fn published_date(post: &Post) -> String {
    post.published_at
        .map(|published_at| published_at.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

fn text(body: String, content_type: &'static str) -> Response {
    body.with_headers([
        ("content-type", content_type),
        ("cache-control", "public, max-age=3600"),
    ])
}
