use laravel::console::{Console, command};
use laravel::prelude::*;

use crate::console::posts_needing_updates;
use crate::jobs::GeneratePostUpdateJob;
use crate::services::ai::AiClient;

/// Queue an AI "what has changed since this was written" note for each 2025/2026 post without one.
#[command("updates:generate")]
async fn updates_generate(
    /// List the posts that would be queued without queueing them.
    #[arg(long)]
    dry_run: bool,
    /// Queue jobs even though AI_PROVIDER is the fake client.
    #[arg(long)]
    allow_fake: bool,
    ai: Inject<dyn AiClient>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let posts = posts_needing_updates().await?;

    if dry_run {
        for post in &posts {
            console.line(format!("{} ({})", post.slug, post.title));
        }
        console.info(format!("{} posts need an update. Nothing was queued.", posts.len()));

        return Ok(0);
    }

    // Fake notes would be shown to readers and would also mark the posts as covered, so the real run would skip them...
    if ai.model() == "fake" && !allow_fake {
        console.error("AI_PROVIDER is the fake client. Set AI_PROVIDER=openrouter, or pass --allow-fake.");

        return Ok(1);
    }

    let count = posts.len();

    for post in posts {
        GeneratePostUpdateJob { post }.dispatch().await?;
    }

    console.success(format!("Queued {count} post update jobs using {}.", ai.model()));

    Ok(0)
}
