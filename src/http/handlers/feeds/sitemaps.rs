use laravel::prelude::*;
use laravel::view::View;

use super::{post_url, published_posts};
use crate::models::Tag;

const PAGES: [&str; 3] = ["/", "/about", "/faq"];

pub async fn index() -> View {
    view(
        "feeds.sitemap_index",
        data! { sitemap => laravel::url::to("/sitemap-0.xml") },
    )
    .with_header("content-type", "application/xml; charset=utf-8")
}

pub async fn show() -> laravel::Result<View> {
    let mut urls: Vec<String> = PAGES.iter().map(|page| laravel::url::to(page)).collect();

    urls.extend(published_posts().await?.iter().map(post_url));

    let tags = Tag::query()
        .has_where(Tag::posts, crate::models::Post::is_published())
        .order_by(Tag::slug)
        .get()
        .await?;
    urls.extend(tags.iter().map(|tag| laravel::url::to(&format!("/tags/{}", tag.slug))));

    Ok(view("feeds.sitemap", data! { urls }).with_header("content-type", "application/xml; charset=utf-8"))
}
