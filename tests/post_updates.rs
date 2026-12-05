use app::config::services::Ai;
use app::jobs::GeneratePostUpdateJob;
use app::models::{ChangeNote, Post};
use app::services::ai::{self, OpenRouterAiClient};
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

fn published_on(date: &str) -> Timestamp {
    format!("{date}T12:00:00Z").parse().expect("a valid date")
}

#[laravel::test]
async fn a_post_keeps_every_update_and_exposes_the_latest(_app: Application) -> laravel::Result<()> {
    let post = Post::factory().published().create().await?;
    create!(ChangeNote::factory() { post: &post, body: "- First pass." }).await?;
    create!(ChangeNote::factory() { post: &post, body: "- Second pass." }).await?;

    let mut post = Post::find_or_fail(post.id).await?;
    post.load(Post::latest_update).await?;

    assert_eq!(post.updates().count().await?, 2);
    assert_eq!(
        post.latest_update.as_ref().map(|note| note.body.as_str()),
        Some("- Second pass.")
    );

    Ok(())
}

#[laravel::test]
async fn deleting_a_post_deletes_its_updates(app: Application) -> laravel::Result<()> {
    let note = ChangeNote::factory().create().await?;

    Post::find_or_fail(note.post_id).await?.delete().await?;

    app.assert_database_missing("post_updates", json!({ "id": note.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn generating_an_update_appends_a_note_each_run(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().published() {
        title: "Edge functions",
        published_at: published_on("2025-03-14"),
    })
    .await?;

    app.job(GeneratePostUpdateJob { post: post.clone() })
        .await
        .assert_succeeded();

    let notes = post.updates().get().await?;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].model, "fake");
    assert!(
        notes[0]
            .body
            .contains("\"Edge functions\" was published on March 14, 2025")
    );

    app.job(GeneratePostUpdateJob { post: post.clone() })
        .await
        .assert_succeeded();

    assert_eq!(post.updates().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn unpublished_posts_get_no_update(app: Application) -> laravel::Result<()> {
    let draft = Post::factory().create().await?;

    app.job(GeneratePostUpdateJob { post: draft.clone() })
        .await
        .assert_succeeded();

    assert_eq!(draft.updates().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_command_queues_only_2025_and_2026_posts_without_updates(app: Application) -> laravel::Result<()> {
    let from_2025 = create!(Post::factory().published() { published_at: published_on("2025-01-01") }).await?;
    let from_2026 = create!(Post::factory().published() { published_at: published_on("2026-12-31") }).await?;
    create!(Post::factory().published() { published_at: published_on("2024-12-31") }).await?;
    create!(Post::factory() { published_at: published_on("2026-06-01") }).await?;
    let covered = create!(Post::factory().published() { published_at: published_on("2025-06-01") }).await?;
    create!(ChangeNote::factory() { post: &covered }).await?;
    let queue = queue::fake();

    app.command("updates:generate --allow-fake")
        .await
        .assert_successful()
        .assert_error_output_contains("Queued 2 post update jobs");

    queue.assert_pushed_times::<GeneratePostUpdateJob>(2);
    queue.assert_pushed_where::<GeneratePostUpdateJob>(|job| job.post.id == from_2025.id);
    queue.assert_pushed_where::<GeneratePostUpdateJob>(|job| job.post.id == from_2026.id);

    Ok(())
}

#[laravel::test]
async fn the_command_refuses_to_publish_fake_updates(app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { published_at: published_on("2025-05-05") }).await?;
    let queue = queue::fake();

    app.command("updates:generate").await.assert_failed();

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn a_dry_run_lists_posts_without_queueing(app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { slug: "still-current", published_at: published_on("2026-02-02") }).await?;
    let queue = queue::fake();

    app.command("updates:generate --dry-run")
        .await
        .assert_successful()
        .assert_output_contains("still-current");

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn the_post_page_shows_the_latest_update(app: Application) -> laravel::Result<()> {
    let post = Post::factory().published().create().await?;
    create!(ChangeNote::factory() { post: &post, body: "- Old note." }).await?;
    create!(ChangeNote::factory() { post: &post, body: "- **Vite 8** replaced Vite 6." }).await?;

    app.get(format!("/posts/{}", post.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Show")
        .has("post.latest_update.generated_on")
        .equals(
            "post.latest_update.body_html",
            "<ul>\n<li><strong>Vite 8</strong> replaced Vite 6.</li>\n</ul>",
        );

    Ok(())
}

#[laravel::test]
async fn the_post_page_has_no_update_panel_without_one(app: Application) -> laravel::Result<()> {
    let post = Post::factory().published().create().await?;

    app.get(format!("/posts/{}", post.slug))
        .await
        .assert_inertia()
        .equals("post.latest_update", json!(null));

    Ok(())
}

fn openrouter(key: Option<&str>) -> Ai {
    Ai {
        provider: "openrouter".into(),
        anthropic_key: None,
        openrouter_key: key.map(Into::into),
        openrouter_model: "google/gemini-4-neon".into(),
    }
}

#[laravel::test]
async fn the_openrouter_client_asks_the_configured_model(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "openrouter.ai/api/v1/chat/completions",
            json!({ "choices": [{ "message": { "role": "assistant", "content": "  - Nothing material has changed.\n" } }] }),
        )
        .prevent_stray_requests();
    let ai = ai::for_provider(&openrouter(Some("sk-or-test")))?;

    let note = ai
        .what_changed("Edge functions", "March 14, 2025", "Deno Deploy...")
        .await?;

    assert_eq!(note, "- Nothing material has changed.");
    assert_eq!(ai.model(), "google/gemini-4-neon");
    http.assert_sent(|request| {
        request.url() == OpenRouterAiClient::URL
            && request.has_header("authorization", "Bearer sk-or-test")
            && request.data()["model"] == "google/gemini-4-neon"
            && request.data()["messages"][0]["content"]
                .as_str()
                .is_some_and(|prompt| prompt.starts_with("This post was published on March 14, 2025."))
    });

    Ok(())
}

#[laravel::test]
async fn the_openrouter_client_surfaces_api_errors(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "openrouter.ai/*",
        client::response()
            .status(401)
            .json(json!({ "error": { "message": "No auth" } })),
    );
    let ai = ai::for_provider(&openrouter(Some("sk-or-bad")))?;

    assert!(ai.what_changed("Title", "May 5, 2025", "Body").await.is_err());

    Ok(())
}

#[laravel::test]
async fn openrouter_needs_an_api_key(_app: Application) -> laravel::Result<()> {
    assert!(ai::for_provider(&openrouter(None)).is_err());
    assert!(ai::for_provider(&openrouter(Some("  "))).is_err());

    Ok(())
}
