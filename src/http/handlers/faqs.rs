use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{Faq, Post};

#[derive(Serialize)]
pub struct FaqGroup {
    pub title: String,
    pub slug: String,
    pub faq: Vec<Faq>,
}

pub async fn index() -> laravel::Result<Page> {
    let groups: Vec<FaqGroup> = Post::query()
        .filter(Post::is_published())
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .get()
        .await?
        .into_iter()
        .filter(|post| !post.faq.is_empty())
        .map(|post| FaqGroup {
            title: post.title,
            slug: post.slug,
            faq: post.faq.0,
        })
        .collect();

    Ok(inertia::render("Faqs/Index", props! { groups }))
}
