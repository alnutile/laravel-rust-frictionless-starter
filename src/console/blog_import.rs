use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::actions;
use crate::config::services::Blog;

/// Import the DailyAI blog from a local checkout of astro-and-zapier-chat...
#[command("blog:import")]
async fn blog_import(
    /// Path to the checkout. Defaults to BLOG_SOURCE_PATH.
    path: Option<PathBuf>,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(checkout) = path.or_else(|| {
        laravel::config()
            .section::<Blog>()
            .source_path
            .clone()
            .map(PathBuf::from)
    }) else {
        return Err(laravel::Error::msg("pass a checkout path or set BLOG_SOURCE_PATH"));
    };

    let summary = actions::blog::import(&checkout).await?;

    console.success(format!(
        "Imported {} posts ({} new, {} updated, {} drafts).",
        summary.created + summary.updated,
        summary.created,
        summary.updated,
        summary.drafts
    ));

    Ok(())
}
