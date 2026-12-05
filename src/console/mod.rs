mod blog_import;
mod inspire;
mod owner_create;
mod updates_generate;

use laravel::schedule::{self, Schedule};
use laravel::time::{Timestamp, ToSpan};

use crate::jobs::{ExpandDraftJob, TagContentJob};
use crate::models::{Post, PostStatus};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    schedule
        .call(sweep_ai_work)
        .name("sweep-ai-work")
        .every_five_minutes()
        .without_overlapping_for(10.minutes());
}

pub async fn sweep_ai_work() -> laravel::Result<()> {
    let drafts = Post::query()
        .filter(Post::status.eq(PostStatus::Draft) & Post::ready_for_ai.eq(true))
        .get()
        .await?;

    for post in drafts {
        ExpandDraftJob { post }.dispatch().await?;
    }

    let untagged = Post::query()
        .filter(Post::is_published() & Post::ai_tagged_at.is_null())
        .doesnt_have(Post::tags)
        .get()
        .await?;

    for post in untagged {
        TagContentJob { post }.dispatch().await?;
    }

    Ok(())
}

/// Published 2025 and 2026 posts with no "what has changed" note yet, so re-runs skip covered posts...
pub async fn posts_needing_updates() -> laravel::Result<Vec<Post>> {
    let from: Timestamp = "2025-01-01T00:00:00Z".parse()?;
    let until: Timestamp = "2027-01-01T00:00:00Z".parse()?;

    Post::query()
        .filter(Post::is_published() & Post::published_at.ge(from) & Post::published_at.lt(until))
        .doesnt_have(Post::updates)
        .order_by(Post::published_at.desc())
        .get()
        .await
}
