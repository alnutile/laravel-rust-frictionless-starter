use laravel::db::seeder;
use laravel::model::create;

use crate::actions;
use crate::config::services::Demo;
use crate::models::{Post, Tag, User};

const PUBLISHED: &[(&str, &str, &str, &[&str])] = &[
    (
        "Tests are the contract",
        "Every behaviour in this starter ships with a test that proves it.",
        "A feature is done when a test says so. The suite runs on every push, and nothing merges to main until it is green.\n\nThat rule is what lets an AI pair, or a new teammate, change code with confidence.",
        &["testing", "principles"],
    ),
    (
        "Expand, then contract",
        "Zero-downtime migrations add before they remove.",
        "Add the new column, deploy code that writes both, backfill, switch reads, and only then drop the old column in a later release.\n\nEach step is safe to deploy on its own, so the running app never sees a schema it does not understand.",
        &["migrations", "deploys"],
    ),
    (
        "Branch, pull request, green, merge, deploy",
        "Main is always deployable because nobody pushes to it directly.",
        "Work happens on a branch. The pull request runs the same checks as production: formatting, lint, tests, and the frontend build.\n\nMerging to main is the deploy button.",
        &[],
    ),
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
        User::email.eq("demo@example.com"),
        create!(User {
            name: "Demo Author",
            password,
            email_verified_at: laravel::now(),
            ..
        }),
    )
    .await?;

    for (title, excerpt, body, tags) in PUBLISHED {
        if Post::query().filter(Post::title.eq(*title)).exists().await? {
            continue;
        }

        let mut post = create!(Post {
            user: &author,
            title: *title,
            excerpt: *excerpt,
            body: *body
        })
        .await?;
        actions::posts::publish(&mut post).await?;

        for name in *tags {
            post.tags().attach(&Tag::named(name).await?).await?;
        }
    }

    let draft = "Queues keep requests fast";

    if !Post::query().filter(Post::title.eq(draft)).exists().await? {
        create!(Post {
            user: &author,
            title: draft,
            excerpt: "Slow work belongs on a worker, not in the request.",
            ready_for_ai: true,
        })
        .await?;
    }

    Ok(())
}
