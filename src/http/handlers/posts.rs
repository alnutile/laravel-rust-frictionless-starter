use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{ChangeNote, Post, PostPolicy, Tag, User};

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
    pub latest_update: Option<PublicUpdate>,
}

/// The newest "what has changed since this was written" note, shown above the post...
#[derive(Serialize)]
pub struct PublicUpdate {
    pub body_html: String,
    pub generated_at: Timestamp,
    pub generated_on: String,
}

impl From<&ChangeNote> for PublicUpdate {
    fn from(note: &ChangeNote) -> Self {
        Self {
            body_html: render_markdown(&note.body),
            generated_at: note.created_at,
            generated_on: note.created_at.format("%B %-d, %Y").to_string(),
        }
    }
}

impl From<Post> for PublicPost {
    fn from(post: Post) -> Self {
        Self {
            published_on: published_on(&post),
            latest_update: post.latest_update.as_ref().map(PublicUpdate::from),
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

pub async fn show(auth: Auth<User>, Params(slug): Params<String>) -> laravel::Result<Response> {
    let (slug, wants_markdown) = match slug.strip_suffix(".md") {
        Some(slug) => (slug.to_owned(), true),
        None => (slug, false),
    };

    let mut post = Post::query().filter(Post::slug.eq(&slug)).first_or_fail().await?;
    auth.authorize(PostPolicy::view, &post).await?;

    post.load((Post::user, Post::tags, Post::latest_update)).await?;

    if wants_markdown {
        return Ok(markdown(&post).with_headers([
            ("content-type", "text/markdown; charset=utf-8"),
            ("cache-control", "public, max-age=3600"),
        ]));
    }

    let is_draft = !post.is_live();
    let post = PublicPost::from(post);

    Ok(inertia::render("Posts/Show", props! { post, isDraft => is_draft }).into_response())
}

/// The clean-markdown twin the old blog served at `/posts/<slug>.md` for AI crawlers...
pub fn markdown(post: &Post) -> String {
    let mut lines = vec![format!("# {}", post.title), String::new()];

    if let Some(excerpt) = &post.excerpt {
        lines.extend([format!("> {excerpt}"), String::new()]);
    }

    lines.push(format!("URL: {}", laravel::url::to(&format!("/posts/{}", post.slug))));

    if let Some(published_at) = post.published_at {
        lines.push(format!("Date: {}", published_at.format("%Y-%m-%d")));
    }

    if !post.tags.is_empty() {
        let tags: Vec<&str> = post.tags.iter().map(|tag| tag.name.as_str()).collect();
        lines.push(format!("Tags: {}", tags.join(", ")));
    }

    lines.extend([
        String::new(),
        post.body.as_deref().unwrap_or_default().trim().to_owned(),
        String::new(),
    ]);

    lines.join("\n")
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
