use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::uploads;
use crate::models::{Post, PostPolicy, User};

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct PostForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(500))]
    pub excerpt: Option<String>,
    #[validate(max_length(50000))]
    pub body: Option<String>,
    #[validate(max_length(2048))]
    pub cover_image: Option<String>,
    #[serde(default)]
    pub ready_for_ai: bool,
    #[fill(skip)]
    #[validate(max_length(255))]
    pub tags: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let posts = Post::query()
        .filter(Post::by(&user))
        .with(Post::tags)
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Dashboard/Posts/Index", props! { posts }))
}

pub async fn create() -> Page {
    inertia::render(
        "Dashboard/Posts/Create",
        props! { uploads_enabled => uploads::is_enabled() },
    )
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    let post = create!(Post { user: &user, ..&input }).await?;

    actions::posts::save_tags(&post, input.tags.as_deref()).await?;

    inertia::flash("toast", "Post created.")?;

    Ok(redirect!(edit, &post))
}

pub async fn edit(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Page> {
    user.authorize(PostPolicy::update, &post).await?;

    post.load(Post::tags).await?;

    let tags = post
        .tags
        .iter()
        .map(|tag| tag.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    Ok(inertia::render(
        "Dashboard/Posts/Edit",
        props! { post, tags, uploads_enabled => uploads::is_enabled() },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
    Valid(input): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    update!(post { ..&input }).await?;

    actions::posts::save_tags(&post, input.tags.as_deref()).await?;

    inertia::flash("toast", "Post saved.")?;

    Ok(redirect!(edit, &post))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    post.delete().await?;

    inertia::flash("toast", "Post deleted.")?;

    Ok(redirect!(index))
}
