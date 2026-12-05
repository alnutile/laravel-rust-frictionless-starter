use laravel::auth::{Access, policy};
use laravel::db::{self, Condition};
use laravel::model::{
    BelongsTo, BelongsToMany, Draft, Faker, HasMany, HasOne, Hooks, IntoCreate, create, factory, model,
};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ChangeNote, Tag, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Published,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Faq {
    pub question: String,
    pub answer: String,
}

#[model(hooks)]
pub struct Post {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub body: Option<String>,
    pub cover_image: Option<String>,
    #[default]
    pub faq: db::Json<Vec<Faq>>,
    #[default]
    pub status: PostStatus,
    pub published_at: Option<Timestamp>,
    #[default]
    pub ready_for_ai: bool,
    pub ai_tagged_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
    #[has_many]
    pub updates: HasMany<ChangeNote>,
    #[has_one(latest_of_many)]
    pub latest_update: HasOne<Option<ChangeNote>>,
}

impl Post {
    pub fn is_published() -> Condition {
        Post::status.eq(PostStatus::Published) & Post::published_at.is_not_null()
    }

    pub fn by(user: &User) -> Condition {
        Post::user_id.eq(user.id)
    }

    pub fn is_live(&self) -> bool {
        self.status == PostStatus::Published && self.published_at.is_some()
    }
}

impl Hooks for Post {
    async fn creating(post: &mut Draft<Self>) -> laravel::Result<()> {
        if post.get(Post::slug).is_some() {
            return Ok(());
        }

        if let Some(title) = post.get(Post::title).cloned() {
            post.set(Post::slug, unique_slug(&title).await?);
        }

        Ok(())
    }
}

async fn unique_slug(title: &str) -> laravel::Result<String> {
    let base = match title.slug() {
        slug if slug.is_empty() => "post".to_owned(),
        slug => slug,
    };

    let mut slug = base.clone();
    let mut suffix = 2;

    while Post::query().filter(Post::slug.eq(&slug)).exists().await? {
        slug = format!("{base}-{suffix}");
        suffix += 1;
    }

    Ok(slug)
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view(user: Option<&User>, post: &Post) -> Access {
        if post.is_live() || user.is_some_and(|user| Self::owns(user, post)) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn update(user: &User, post: &Post) -> Access {
        Self::owner_only(user, post)
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        Self::owner_only(user, post)
    }
}

impl PostPolicy {
    fn owns(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }

    fn owner_only(user: &User, post: &Post) -> Access {
        if Self::owns(user, post) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            user: User::factory(),
            title: fake.sentence(),
            excerpt: fake.sentence(),
            body: fake.paragraph(),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.status(PostStatus::Published).published_at(laravel::now()))
    }

    pub fn ready_for_ai(self) -> Self {
        self.state(|post, _| post.body(None::<String>).ready_for_ai(true))
    }
}
