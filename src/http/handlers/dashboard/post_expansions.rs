use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::jobs::ExpandDraftJob;
use crate::models::{Post, PostPolicy, PostStatus, User};

pub async fn store(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    if post.status != PostStatus::Draft {
        invalid!(post => "Only drafts can be expanded by the AI.");
    }

    update!(post { ready_for_ai: true }).await?;

    ExpandDraftJob { post }.dispatch().await?;

    inertia::flash("toast", "The AI is expanding your draft.")?;

    Ok(Redirect::back())
}
