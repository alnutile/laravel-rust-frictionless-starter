use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Post, PostPolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    actions::posts::publish(&mut post).await?;

    inertia::flash("toast", "Post published.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    actions::posts::unpublish(&mut post).await?;

    inertia::flash("toast", "Post moved back to drafts.")?;

    Ok(Redirect::back())
}
