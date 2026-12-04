use app::models::{Post, PostStatus, Tag, User};
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;

const CHECKOUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/blog");

async fn owner() -> laravel::Result<User> {
    create!(User::factory() { email: User::OWNER_EMAIL }).await
}

async fn tag_names(post: &Post) -> laravel::Result<Vec<String>> {
    let mut names: Vec<String> = post.tags().get().await?.into_iter().map(|tag| tag.name).collect();
    names.sort();

    Ok(names)
}

#[laravel::test]
async fn it_imports_posts_with_their_frontmatter(app: Application) -> laravel::Result<()> {
    let author = owner().await?;

    app.command_args(["blog:import", CHECKOUT])
        .await
        .assert_successful()
        .assert_error_output_contains("Imported 3 posts (3 new, 0 updated, 1 drafts).");

    let post = Post::first_where(Post::slug.eq("agents-what-why-how-3f2"))
        .await?
        .expect("imported post");

    assert_eq!(post.title, "Agents: What, Why, How");
    assert_eq!(post.excerpt.as_deref(), Some("A practical look at agents."));
    assert_eq!(
        post.cover_image.as_deref(),
        Some("/images/agents-what-why-how/cover.png")
    );
    assert_eq!(post.user_id, author.id);
    assert_eq!(post.faq.len(), 1);
    assert_eq!(post.faq[0].question, "What is an agent?");
    assert_eq!(post.faq[0].answer, "A loop that calls tools.");
    assert_eq!(post.status, PostStatus::Published);
    assert_eq!(
        post.published_at.expect("published_at").to_string(),
        "2025-12-28T00:00:00Z"
    );
    assert!(post.body.as_deref().expect("body").starts_with("\n## Why agents\n"));
    assert!(
        post.body
            .as_deref()
            .expect("body")
            .contains("```bash\necho \"hello\"\n```")
    );
    assert_eq!(tag_names(&post).await?, ["agents", "ai"]);

    Ok(())
}

#[laravel::test]
async fn it_keeps_quoted_titles_and_tags(app: Application) -> laravel::Result<()> {
    owner().await?;

    app.command_args(["blog:import", CHECKOUT]).await.assert_successful();

    let post = Post::first_where(Post::slug.eq("edge-functions"))
        .await?
        .expect("imported post");

    assert_eq!(post.title, "I am on \"The AI Fix\" podcast");
    assert_eq!(
        post.cover_image.as_deref(),
        Some("https://substackcdn.com/image/fetch/cover.png")
    );
    assert_eq!(tag_names(&post).await?, ["edge-functions", "supabase"]);

    Ok(())
}

#[laravel::test]
async fn draft_posts_import_as_drafts(app: Application) -> laravel::Result<()> {
    owner().await?;

    app.command_args(["blog:import", CHECKOUT]).await.assert_successful();

    let draft = Post::first_where(Post::slug.eq("loop-engineering"))
        .await?
        .expect("draft");

    assert_eq!(draft.status, PostStatus::Draft);
    assert!(!draft.is_live());
    assert_eq!(draft.cover_image, None);
    assert_eq!(Post::query().filter(Post::is_published()).count().await?, 2);

    app.get("/posts/loop-engineering").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn importing_twice_updates_instead_of_duplicating(app: Application) -> laravel::Result<()> {
    owner().await?;

    app.command_args(["blog:import", CHECKOUT]).await.assert_successful();

    let mut post = Post::first_where(Post::slug.eq("edge-functions"))
        .await?
        .expect("imported post");
    update!(post {
        title: "Edited by hand"
    })
    .await?;

    app.command_args(["blog:import", CHECKOUT])
        .await
        .assert_successful()
        .assert_error_output_contains("(0 new, 3 updated, 1 drafts)");

    let post = Post::first_where(Post::slug.eq("edge-functions"))
        .await?
        .expect("imported post");

    assert_eq!(Post::query().count().await?, 3);
    assert_eq!(Tag::query().count().await?, 4);
    assert_eq!(post.title, "I am on \"The AI Fix\" podcast");
    assert_eq!(tag_names(&post).await?, ["edge-functions", "supabase"]);

    Ok(())
}

fn app_with_blog_source() -> Application {
    app::testing::configure()
        .with_env("BLOG_SOURCE_PATH", CHECKOUT)
        .create()
}

#[laravel::test(app = app_with_blog_source)]
async fn the_checkout_path_defaults_to_the_blog_source_setting(app: Application) -> laravel::Result<()> {
    owner().await?;

    app.command("blog:import").await.assert_successful();

    assert_eq!(Post::query().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn the_import_needs_the_owner_account(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: User::DEMO_EMAIL }).await?;

    app.command_args(["blog:import", CHECKOUT]).await.assert_failed();

    assert_eq!(Post::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_ai_sweep_leaves_imported_posts_alone(app: Application) -> laravel::Result<()> {
    owner().await?;
    app.command_args(["blog:import", CHECKOUT]).await.assert_successful();
    let queue = queue::fake();

    app::console::sweep_ai_work().await?;

    queue.assert_nothing_pushed();

    Ok(())
}
