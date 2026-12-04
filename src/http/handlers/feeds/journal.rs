use laravel::prelude::*;

use super::{published_date, published_posts, text};

pub async fn index() -> laravel::Result<Response> {
    let mut lines = vec![
        "# Journal — DailyAi".to_owned(),
        String::new(),
        "> Practical writing on AI, no-code, and the workflows that actually save time. Every post, newest first, by Alfred Nutile.".to_owned(),
        String::new(),
    ];

    for post in published_posts().await? {
        lines.push(format!(
            "- [{}]({}) ({}): {}",
            post.title,
            laravel::url::to(&format!("/posts/{}.md", post.slug)),
            published_date(&post),
            post.excerpt.as_deref().unwrap_or_default()
        ));
    }

    lines.push(String::new());

    Ok(text(lines.join("\n"), "text/markdown; charset=utf-8"))
}
