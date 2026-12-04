use laravel::model::update;
use laravel::time::Timestamp;

use crate::jobs::TagContentJob;
use crate::models::{Post, PostStatus, Tag};

/// Sync the comma-separated tags an author typed, or let the AI tag the post when they typed none...
pub async fn save_tags(post: &Post, tags: Option<&str>) -> laravel::Result<()> {
    let names: Vec<&str> = tags
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect();

    if names.is_empty() {
        post.tags().sync(Vec::<u64>::new()).await?;
        TagContentJob { post: post.clone() }.dispatch().await?;

        return Ok(());
    }

    let mut tag_ids = Vec::new();

    for name in names {
        tag_ids.push(Tag::named(name).await?.id);
    }

    post.tags().sync(&tag_ids).await?;

    Ok(())
}

pub async fn publish(post: &mut Post) -> laravel::Result<()> {
    let published_at = post.published_at.unwrap_or_else(|| laravel::now().timestamp());

    update!(post {
        status: PostStatus::Published,
        published_at
    })
    .await?;

    Ok(())
}

pub async fn unpublish(post: &mut Post) -> laravel::Result<()> {
    update!(post {
        status: PostStatus::Draft,
        published_at: None::<Timestamp>
    })
    .await?;

    Ok(())
}
