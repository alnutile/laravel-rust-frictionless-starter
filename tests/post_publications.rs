use app::models::{Post, PostStatus, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn owners_can_publish_a_draft(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &author).create().await?;

    app.post(format!("/dashboard/posts/{}/publication", post.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.status, PostStatus::Published);
    assert!(post.published_at.is_some());

    app.get(format!("/posts/{}", post.slug)).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn owners_can_unpublish_a_post(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().published().for_(Post::user, &author).create().await?;

    app.delete(format!("/dashboard/posts/{}/publication", post.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.status, PostStatus::Draft);
    assert!(post.published_at.is_none());

    app.get(format!("/posts/{}", post.slug)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_publish_a_post(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.post(format!("/dashboard/posts/{}/publication", post.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert_eq!(Post::find_or_fail(post.id).await?.status, PostStatus::Draft);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_publish_a_post(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.post(format!("/dashboard/posts/{}/publication", post.id))
        .await
        .assert_redirect_to("/login");

    assert_eq!(Post::find_or_fail(post.id).await?.status, PostStatus::Draft);

    Ok(())
}
