use app::jobs::ExpandDraftJob;
use app::models::{Post, User};
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn owners_can_queue_a_draft_for_ai_expansion(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &author).create().await?;
    let queue = queue::fake();

    app.post(format!("/dashboard/posts/{}/expansion", post.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    assert!(Post::find_or_fail(post.id).await?.ready_for_ai);
    queue.assert_pushed_where::<ExpandDraftJob>(|job| job.post.id == post.id);

    Ok(())
}

#[laravel::test]
async fn published_posts_cannot_be_expanded(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().published().for_(Post::user, &author).create().await?;
    let queue = queue::fake();

    app.post(format!("/dashboard/posts/{}/expansion", post.id))
        .acting_as(&author)
        .await
        .assert_invalid(&["post"]);

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_expand_a_draft(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let stranger = User::factory().create().await?;
    let queue = queue::fake();

    app.post(format!("/dashboard/posts/{}/expansion", post.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    queue.assert_nothing_pushed();

    Ok(())
}
