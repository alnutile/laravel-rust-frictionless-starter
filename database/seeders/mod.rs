use laravel::db::seeder;
use laravel::model::create;

use crate::actions::blog::AUTHOR_EMAIL;
use crate::config::services::Demo;
use crate::models::{Post, User};

const RETIRED_DEMO_POSTS: &[&str] = &[
    "Tests are the contract",
    "Expand, then contract",
    "Branch, pull request, green, merge, deploy",
    "Queues keep requests fast",
];

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    demo().await
}

#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    let Some(password) = laravel::config().section::<Demo>().password.clone() else {
        return Err(laravel::Error::msg("set DEMO_PASSWORD before seeding the demo content"));
    };

    let author = User::first_or_create(
        User::email.eq(AUTHOR_EMAIL),
        create!(User {
            name: "Demo Author",
            password,
            email_verified_at: laravel::now(),
            ..
        }),
    )
    .await?;

    // The blog now comes from `blog:import`, so the placeholder posts the first release seeded are removed...
    Post::query()
        .filter(Post::user_id.eq(author.id) & Post::title.is_in(RETIRED_DEMO_POSTS.to_vec()))
        .delete()
        .await?;

    Ok(())
}
