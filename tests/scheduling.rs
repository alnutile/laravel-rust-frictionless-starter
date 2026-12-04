use app::jobs::{ExpandDraftJob, TagContentJob};
use app::models::{Post, Tag};
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_sweep_expands_drafts_marked_ready_for_ai(_app: Application) -> laravel::Result<()> {
    let ready = Post::factory().ready_for_ai().create().await?;
    Post::factory().create().await?;
    create!(Post::factory().published() { ready_for_ai: true }).await?;
    let queue = queue::fake();

    app::console::sweep_ai_work().await?;

    queue.assert_pushed_times::<ExpandDraftJob>(1);
    queue.assert_pushed_where::<ExpandDraftJob>(|job| job.post.id == ready.id);

    Ok(())
}

#[laravel::test]
async fn the_sweep_tags_untagged_published_posts(_app: Application) -> laravel::Result<()> {
    let untagged = Post::factory().published().create().await?;
    let tagged = Post::factory().published().create().await?;
    tagged.tags().attach(&Tag::factory().create().await?).await?;
    Post::factory().create().await?;
    let queue = queue::fake();

    app::console::sweep_ai_work().await?;

    queue.assert_pushed_times::<TagContentJob>(1);
    queue.assert_pushed_where::<TagContentJob>(|job| job.post.id == untagged.id);

    Ok(())
}

#[laravel::test]
async fn the_sweep_does_not_retag_posts_the_ai_already_tried(_app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { ai_tagged_at: laravel::now() }).await?;
    let queue = queue::fake();

    app::console::sweep_ai_work().await?;

    queue.assert_nothing_pushed();

    Ok(())
}
