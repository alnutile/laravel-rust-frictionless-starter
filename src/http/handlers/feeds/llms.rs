use laravel::prelude::*;

use super::{SITE_DESCRIPTION, post_url, published_date, published_posts, text};

pub async fn index() -> laravel::Result<Response> {
    let mut lines = vec![
        "# DailyAi — Alfred Nutile".to_owned(),
        String::new(),
        format!("> {SITE_DESCRIPTION}"),
        String::new(),
        "Written by Alfred Nutile. New posts are added regularly.".to_owned(),
        String::new(),
        "## Posts".to_owned(),
        String::new(),
    ];

    for post in published_posts().await? {
        lines.push(format!(
            "- [{}]({}) ({}): {}",
            post.title,
            post_url(&post),
            published_date(&post),
            post.excerpt.as_deref().unwrap_or_default()
        ));
    }

    lines.extend([
        String::new(),
        "## Pages".to_owned(),
        String::new(),
        format!("- [About]({}): About Alfred Nutile and DailyAi", laravel::url::to("/about")),
        format!("- [Journal]({}): Every post, newest first", laravel::url::to("/journal")),
        String::new(),
        "## Optional".to_owned(),
        String::new(),
        format!(
            "- [Full text of every post]({}): all post content concatenated in one file",
            laravel::url::to("/llms-full.txt")
        ),
        "Every post also has a clean-markdown twin at the same path with a `.md` suffix (e.g. `/posts/<slug>.md`, `/about.md`, `/journal.md`).".to_owned(),
        format!("- [RSS feed]({})", laravel::url::to("/rss.xml")),
        String::new(),
    ]);

    Ok(text(lines.join("\n"), "text/plain; charset=utf-8"))
}
