use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Post, PostPolicy, Tag, User};

#[laravel::query]
#[derive(Serialize)]
pub struct PostFilters {
    #[validate(max_length(255))]
    pub tag: Option<String>,
}

#[derive(Serialize)]
pub struct PostCard {
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub cover_image: Option<String>,
    pub published_at: Option<Timestamp>,
    pub published_on: Option<String>,
    pub author: String,
    pub tags: Vec<Tag>,
}

impl From<Post> for PostCard {
    fn from(post: Post) -> Self {
        Self {
            published_on: published_on(&post),
            author: post.user.name.clone(),
            tags: post.tags.iter().cloned().collect(),
            title: post.title,
            slug: post.slug,
            excerpt: post.excerpt,
            cover_image: post.cover_image,
            published_at: post.published_at,
        }
    }
}

#[derive(Serialize)]
pub struct PublicPost {
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub body_html: String,
    pub cover_image: Option<String>,
    pub published_at: Option<Timestamp>,
    pub published_on: Option<String>,
    pub author: String,
    pub tags: Vec<Tag>,
}

impl From<Post> for PublicPost {
    fn from(post: Post) -> Self {
        Self {
            published_on: published_on(&post),
            body_html: render_markdown(post.body.as_deref().unwrap_or_default()),
            author: post.user.name.clone(),
            tags: post.tags.iter().cloned().collect(),
            title: post.title,
            slug: post.slug,
            excerpt: post.excerpt,
            cover_image: post.cover_image,
            published_at: post.published_at,
        }
    }
}

pub async fn index(Query(filters): Query<PostFilters>) -> laravel::Result<Page> {
    let mut posts = Post::query().filter(Post::is_published());

    if let Some(tag) = &filters.tag {
        posts = posts.has_where(Post::tags, Tag::slug.eq(tag));
    }

    let posts: Vec<PostCard> = posts
        .with((Post::user, Post::tags))
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .get()
        .await?
        .into_iter()
        .map(PostCard::from)
        .collect();

    let tags = Tag::query()
        .has_where(Tag::posts, Post::is_published())
        .order_by(Tag::name)
        .get()
        .await?;

    Ok(inertia::render("Posts/Index", props! { posts, tags, filters }))
}

pub async fn show(auth: Auth<User>, mut post: Post) -> laravel::Result<Page> {
    auth.authorize(PostPolicy::view, &post).await?;

    post.load((Post::user, Post::tags)).await?;

    let is_draft = !post.is_live();
    let post = PublicPost::from(post);

    Ok(inertia::render("Posts/Show", props! { post, isDraft => is_draft }))
}

/// Matches the live blog's "December 28, 2025" dates...
fn published_on(post: &Post) -> Option<String> {
    post.published_at
        .map(|published_at| published_at.format("%B %-d, %Y").to_string())
}

/// Raw HTML in a post is escaped rather than rendered, so author markdown can't inject script...
fn render_markdown(body: &str) -> String {
    markdown::to_html_with_options(body, &markdown::Options::gfm()).unwrap_or_else(|_| markdown::to_html(body))
}
