use laravel::prelude::*;

use super::{SITE_DESCRIPTION, published_posts, text};
use crate::http::handlers::posts;

pub async fn index() -> laravel::Result<Response> {
    let mut parts = vec![format!(
        "# DailyAi — Full content\n\n> Every post on DailyAi in full, newest first. {SITE_DESCRIPTION}\n"
    )];

    for post in published_posts().await? {
        parts.push(format!("---\n\n{}", posts::markdown(&post)));
    }

    Ok(text(parts.join("\n"), "text/plain; charset=utf-8"))
}
