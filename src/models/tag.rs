use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::Post;

#[model]
pub struct Tag {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

impl Tag {
    pub async fn named(name: &str) -> laravel::Result<Tag> {
        let name = name.trim();

        Tag::first_or_create(Tag::slug.eq(name.slug()), create!(Tag { name, .. })).await
    }
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        let name = fake.unique().word();

        create!(Tag {
            slug: name.slug(),
            name,
        })
    }
}
