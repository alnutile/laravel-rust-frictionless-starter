use app::models::{Post, Tag, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_lists_only_published_posts(app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { title: "Shipped Post" }).await?;
    create!(Post::factory() { title: "Secret Draft" }).await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Index")
        .has_count("posts", 1)
        .equals("posts.0.title", "Shipped Post");

    Ok(())
}

#[laravel::test]
async fn the_home_page_never_exposes_author_emails(app: Application) -> laravel::Result<()> {
    Post::factory().published().create().await?;

    app.get("/")
        .await
        .assert_inertia()
        .has("posts.0.author")
        .missing("posts.0.user")
        .missing("posts.0.author.email");

    Ok(())
}

#[laravel::test]
async fn the_home_page_filters_by_tag(app: Application) -> laravel::Result<()> {
    let rust = create!(Tag::factory() { name: "Rust", slug: "rust" }).await?;
    let tagged = create!(Post::factory().published() { title: "Tagged" }).await?;
    create!(Post::factory().published() { title: "Untagged" }).await?;
    tagged.tags().attach(&rust).await?;

    app.get("/?tag=rust")
        .await
        .assert_inertia()
        .has_count("posts", 1)
        .equals("posts.0.title", "Tagged")
        .equals("filters.tag", "rust");

    Ok(())
}

#[laravel::test]
async fn the_tag_list_only_counts_published_posts(app: Application) -> laravel::Result<()> {
    let draft = Post::factory().create().await?;
    let hidden = create!(Tag::factory() { name: "Hidden", slug: "hidden" }).await?;
    draft.tags().attach(&hidden).await?;

    app.get("/").await.assert_inertia().has_count("tags", 0);

    Ok(())
}

#[laravel::test]
async fn guests_can_read_a_published_post(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().published() { title: "Hello World" }).await?;

    app.get(format!("/posts/{}", post.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Show")
        .equals("post.title", "Hello World")
        .equals("isDraft", false);

    Ok(())
}

#[laravel::test]
async fn drafts_are_invisible_to_guests(app: Application) -> laravel::Result<()> {
    let draft = Post::factory().create().await?;

    app.get(format!("/posts/{}", draft.slug)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn drafts_are_invisible_to_other_users(app: Application) -> laravel::Result<()> {
    let draft = Post::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.get(format!("/posts/{}", draft.slug))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn authors_can_preview_their_own_drafts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let draft = Post::factory().for_(Post::user, &author).create().await?;

    app.get(format!("/posts/{}", draft.slug))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("isDraft", true);

    Ok(())
}

#[laravel::test]
async fn unknown_slugs_are_not_found(app: Application) {
    app.get("/posts/does-not-exist").await.assert_not_found();
}
