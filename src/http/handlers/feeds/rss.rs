use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use super::{post_url, published_posts};

#[derive(Serialize)]
struct Item {
    title: String,
    link: String,
    description: Option<String>,
    published: Option<String>,
}

pub async fn index() -> laravel::Result<View> {
    let items: Vec<Item> = published_posts()
        .await?
        .into_iter()
        .map(|post| Item {
            link: post_url(&post),
            published: post
                .published_at
                .map(|at| at.strftime("%a, %d %b %Y %H:%M:%S GMT").to_string()),
            title: post.title,
            description: post.excerpt,
        })
        .collect();

    Ok(view("feeds.rss", data! { items, site => laravel::url::to("/") })
        .with_header("content-type", "application/xml; charset=utf-8"))
}
