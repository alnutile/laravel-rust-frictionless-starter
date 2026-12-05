use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::models::{ChangeNote, Post, PostStatus, Tag};
use crate::services::ai::AiClient;

#[derive(Queueable)]
pub struct TagContentJob {
    pub post: Post,
}

#[job(name = "posts.tag_content")]
impl TagContentJob {
    async fn handle(self, ai: Inject<dyn AiClient>) -> laravel::Result<()> {
        let mut post = self.post;

        if post.tags().count().await? > 0 {
            return Ok(());
        }

        let body = post.body.clone().unwrap_or_default();
        let mut tag_ids = Vec::new();

        for name in ai.suggest_tags(&post.title, &body).await? {
            tag_ids.push(Tag::named(&name).await?.id);
        }

        post.tags().attach(&tag_ids).await?;

        update!(post {
            ai_tagged_at: laravel::now()
        })
        .await?;

        Ok(())
    }
}

#[derive(Queueable)]
pub struct ExpandDraftJob {
    pub post: Post,
}

#[job(name = "posts.expand_draft")]
impl ExpandDraftJob {
    async fn handle(self, ai: Inject<dyn AiClient>) -> laravel::Result<()> {
        let mut post = self.post;

        if post.status != PostStatus::Draft || !post.ready_for_ai {
            return Ok(());
        }

        let body = ai.expand_draft(&post.title, post.excerpt.as_deref()).await?;

        update!(post {
            body,
            ready_for_ai: false
        })
        .await?;

        Ok(())
    }
}

#[derive(Queueable)]
pub struct GeneratePostUpdateJob {
    pub post: Post,
}

#[job(name = "posts.generate_update")]
impl GeneratePostUpdateJob {
    async fn handle(self, ai: Inject<dyn AiClient>) -> laravel::Result<()> {
        let post = self.post;

        let Some(published_at) = post.published_at else {
            return Ok(());
        };

        let body = ai
            .what_changed(
                &post.title,
                &published_at.format("%B %-d, %Y").to_string(),
                post.body.as_deref().unwrap_or_default(),
            )
            .await?;

        create!(ChangeNote {
            post: &post,
            body,
            model: ai.model(),
        })
        .await?;

        Ok(())
    }
}
