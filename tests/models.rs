use app::models::{Post, PostStatus, Tag, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn posts_get_a_slug_from_their_title(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let post = create!(Post {
        user: &user,
        title: "Hello Rust World"
    })
    .await?;

    assert_eq!(post.slug, "hello-rust-world");
    assert_eq!(post.status, PostStatus::Draft);
    assert!(!post.ready_for_ai);

    Ok(())
}

#[laravel::test]
async fn duplicate_titles_get_unique_slugs(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(Post {
        user: &user,
        title: "Same Title"
    })
    .await?;
    let second = create!(Post {
        user: &user,
        title: "Same Title"
    })
    .await?;
    let third = create!(Post {
        user: &user,
        title: "Same Title"
    })
    .await?;

    assert_eq!(second.slug, "same-title-2");
    assert_eq!(third.slug, "same-title-3");

    Ok(())
}

#[laravel::test]
async fn the_published_scope_excludes_drafts(_app: Application) -> laravel::Result<()> {
    let published = Post::factory().published().create().await?;
    Post::factory().create().await?;

    let ids = Post::query().filter(Post::is_published()).pluck(Post::id).await?;

    assert_eq!(ids, vec![published.id]);

    Ok(())
}

#[laravel::test]
async fn tags_are_found_or_created_by_slug(_app: Application) -> laravel::Result<()> {
    let first = Tag::named("Rust Lang").await?;
    let again = Tag::named("rust lang").await?;

    assert_eq!(first.id, again.id);
    assert_eq!(first.slug, "rust-lang");

    Ok(())
}

#[laravel::test]
async fn posts_can_be_tagged(_app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let tag = Tag::factory().create().await?;

    post.tags().attach(&tag).await?;

    assert_eq!(post.tags().count().await?, 1);

    Ok(())
}
