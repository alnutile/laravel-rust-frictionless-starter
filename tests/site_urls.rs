use app::models::{Faq, Post, Tag};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn tagged_post(title: &str, tag: &str) -> laravel::Result<Post> {
    let tag = create!(Tag::factory() { name: tag, slug: tag }).await?;
    let post = create!(Post::factory().published() { title }).await?;
    post.tags().attach(&tag).await?;

    Ok(post)
}

#[laravel::test]
async fn tag_pages_live_at_the_old_blog_urls(app: Application) -> laravel::Result<()> {
    tagged_post("Tagged", "ci-cd").await?;
    create!(Post::factory().published() { title: "Untagged" }).await?;

    for uri in ["/tags/ci-cd", "/tags/ci-cd/"] {
        app.get(uri)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Posts/Index")
            .has_count("posts", 1)
            .equals("posts.0.title", "Tagged")
            .equals("filters.tag", "ci-cd");
    }

    app.get("/tags/nope").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn posts_keep_their_trailing_slash_urls(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().published() { title: "Hello" }).await?;

    app.get(format!("/posts/{}", post.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Show");

    Ok(())
}

#[laravel::test]
async fn every_post_has_a_markdown_twin(app: Application) -> laravel::Result<()> {
    let post = tagged_post("Markdown Twin", "ai").await?;

    app.get(format!("/posts/{}.md", post.slug))
        .await
        .assert_ok()
        .assert_header("content-type", "text/markdown; charset=utf-8")
        .assert_see("# Markdown Twin")
        .assert_see(&format!("/posts/{}", post.slug))
        .assert_see("Tags: ai");

    Ok(())
}

#[laravel::test]
async fn draft_markdown_twins_are_hidden_from_guests(app: Application) -> laravel::Result<()> {
    let draft = Post::factory().create().await?;

    app.get(format!("/posts/{}.md", draft.slug)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_about_page_renders(app: Application) {
    app.get("/about/").await.assert_ok().assert_inertia().component("About");
}

#[laravel::test]
async fn the_faq_page_collects_answers_from_published_posts(app: Application) -> laravel::Result<()> {
    let faq = Json(vec![Faq {
        question: "What is an agent?".to_owned(),
        answer: "A loop that calls tools.".to_owned(),
    }]);
    create!(Post::factory().published() { title: "With FAQ", faq: faq.clone() }).await?;
    create!(Post::factory() { title: "Draft FAQ", faq }).await?;
    create!(Post::factory().published() { title: "No FAQ" }).await?;

    app.get("/faq")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Faqs/Index")
        .has_count("groups", 1)
        .equals("groups.0.title", "With FAQ")
        .equals("groups.0.faq.0.question", "What is an agent?");

    Ok(())
}

#[laravel::test]
async fn retired_pages_redirect_home(app: Application) {
    app.get("/journal").await.assert_redirect_to("/");
    app.get("/styleguide").await.assert_redirect_to("/");
}

#[laravel::test]
async fn the_rss_feed_lists_published_posts(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().published() { title: "Feed & Friends" }).await?;
    create!(Post::factory() { title: "Secret Draft" }).await?;

    app.get("/rss.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8")
        .assert_see("<rss version=\"2.0\">")
        .assert_see("Feed &amp; Friends")
        .assert_see(&post.slug)
        .assert_dont_see("Secret Draft");

    Ok(())
}

#[laravel::test]
async fn the_sitemap_lists_pages_posts_and_tags(app: Application) -> laravel::Result<()> {
    let post = tagged_post("Mapped", "docker").await?;
    let draft = Post::factory().create().await?;

    app.get("/sitemap-index.xml")
        .await
        .assert_ok()
        .assert_see("sitemap-0.xml");

    app.get("/sitemap-0.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8")
        .assert_see(&post.slug)
        .assert_see("docker")
        .assert_see("about")
        .assert_dont_see(&draft.slug);

    Ok(())
}

#[laravel::test]
async fn llms_files_describe_the_published_posts(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().published() { title: "For The Robots", body: "Full body text." }).await?;
    create!(Post::factory() { title: "Secret Draft" }).await?;

    app.get("/llms.txt")
        .await
        .assert_ok()
        .assert_header("content-type", "text/plain; charset=utf-8")
        .assert_see("[For The Robots]")
        .assert_dont_see("Secret Draft");

    app.get("/llms-full.txt")
        .await
        .assert_ok()
        .assert_see("# For The Robots")
        .assert_see("Full body text.")
        .assert_dont_see("Secret Draft");

    app.get("/journal.md")
        .await
        .assert_ok()
        .assert_see(&format!("/posts/{}.md", post.slug));

    Ok(())
}

#[laravel::test]
async fn the_root_domain_redirects_to_the_blog(app: Application) {
    for host in ["dailyai.studio", "www.dailyai.studio"] {
        app.get("/")
            .header("host", host)
            .await
            .assert_redirect_to("https://chat.dailyai.studio/");

        app.get("/posts/hello-world")
            .header("host", host)
            .await
            .assert_redirect_to("https://chat.dailyai.studio/posts/hello-world");
    }
}
