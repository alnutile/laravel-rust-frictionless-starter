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

#[laravel::test]
async fn post_bodies_render_markdown_to_html(app: Application) -> laravel::Result<()> {
    let body = "## Getting started\n\nSome **bold** text.\n\n```rust\nfn main() {}\n```\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n<script>alert(1)</script>\n";
    let post = create!(Post::factory().published() { body }).await?;

    app.get(format!("/posts/{}", post.slug))
        .await
        .assert_inertia()
        .missing("post.body")
        .satisfies("post.body_html", |html: String| {
            html.contains("<h2>Getting started</h2>")
                && html.contains("<strong>bold</strong>")
                && html.contains("<pre><code class=\"language-rust\">fn main() {}")
                && html.contains("<table>")
                && !html.contains("## Getting started")
                && !html.contains("<script>")
        });

    Ok(())
}

#[laravel::test]
async fn cover_images_appear_on_the_list_and_the_post(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().published() { cover_image: "/images/hello/cover.png" }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("posts.0.cover_image", "/images/hello/cover.png");

    app.get(format!("/posts/{}", post.slug))
        .await
        .assert_inertia()
        .equals("post.cover_image", "/images/hello/cover.png");

    Ok(())
}

#[laravel::test]
async fn dates_are_shown_the_way_the_blog_writes_them(app: Application) -> laravel::Result<()> {
    let published_at: laravel::time::Timestamp = "2025-12-28T00:00:00Z".parse()?;
    let post = create!(Post::factory().published() { published_at }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("posts.0.published_on", "December 28, 2025");

    app.get(format!("/posts/{}", post.slug))
        .await
        .assert_inertia()
        .equals("post.published_on", "December 28, 2025");

    Ok(())
}

#[laravel::test]
async fn the_home_page_lists_posts_newest_first(app: Application) -> laravel::Result<()> {
    let older: laravel::time::Timestamp = "2019-05-01T00:00:00Z".parse()?;
    let newer: laravel::time::Timestamp = "2026-11-30T00:00:00Z".parse()?;
    create!(Post::factory().published() { title: "Older", published_at: older }).await?;
    create!(Post::factory().published() { title: "Newer", published_at: newer }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("posts.0.title", "Newer")
        .equals("posts.1.title", "Older");

    Ok(())
}
