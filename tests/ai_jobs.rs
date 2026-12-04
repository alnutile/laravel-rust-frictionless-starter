use app::jobs::{ExpandDraftJob, TagContentJob};
use app::models::{Post, Tag};
use app::services::ai::{AiClient, FakeAiClient};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_fake_ai_suggests_deterministic_tags(_app: Application) -> laravel::Result<()> {
    let ai = FakeAiClient;

    let tags = ai
        .suggest_tags(
            "Rust migrations",
            "Migrations should expand before they contract. Rust helps.",
        )
        .await?;

    assert_eq!(tags, ["migrations", "rust", "contract"]);
    assert_eq!(
        tags,
        ai.suggest_tags(
            "Rust migrations",
            "Migrations should expand before they contract. Rust helps."
        )
        .await?
    );

    Ok(())
}

#[laravel::test]
async fn tagging_a_post_attaches_ai_tags(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() {
        title: "Zero downtime deploys",
        body: "Deploys should be boring. Boring deploys are zero downtime deploys.",
    })
    .await?;

    app.job(TagContentJob { post: post.clone() }).await.assert_succeeded();

    let post = Post::find_or_fail(post.id).await?;
    let tags = post.tags().query().order_by(Tag::name).pluck(Tag::name).await?;

    assert_eq!(tags, ["deploys", "downtime", "zero"]);
    assert!(post.ai_tagged_at.is_some());

    Ok(())
}

#[laravel::test]
async fn tagging_skips_posts_that_already_have_tags(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let tag = Tag::factory().create().await?;
    post.tags().attach(&tag).await?;

    app.job(TagContentJob { post: post.clone() }).await.assert_succeeded();

    assert_eq!(post.tags().count().await?, 1);
    assert!(Post::find_or_fail(post.id).await?.ai_tagged_at.is_none());

    Ok(())
}

#[laravel::test]
async fn expanding_a_draft_writes_its_body(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().ready_for_ai() {
        title: "Queues in Rust",
        excerpt: "Why background work matters.",
    })
    .await?;

    app.job(ExpandDraftJob { post: post.clone() }).await.assert_succeeded();

    let post = Post::find_or_fail(post.id).await?;
    let body = post.body.expect("the draft was expanded");

    assert!(body.starts_with("Queues in Rust is worth a closer look. Why background work matters."));
    assert!(!post.ready_for_ai);

    Ok(())
}

#[laravel::test]
async fn expanding_leaves_published_posts_alone(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().published() { body: "Hand written.", ready_for_ai: true }).await?;

    app.job(ExpandDraftJob { post: post.clone() }).await.assert_succeeded();

    assert_eq!(
        Post::find_or_fail(post.id).await?.body.as_deref(),
        Some("Hand written.")
    );

    Ok(())
}

#[laravel::test]
async fn deleted_posts_are_skipped(app: Application) -> laravel::Result<()> {
    let post = Post::factory().ready_for_ai().create().await?;
    let job = ExpandDraftJob { post: post.clone() };
    post.delete().await?;

    app.job(job).await.assert_deleted();

    Ok(())
}
