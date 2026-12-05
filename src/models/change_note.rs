use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Post;

/// A row in `post_updates`: an AI note on what has changed since a post was published. Re-runs append, so history is kept...
#[model(table = "post_updates")]
pub struct ChangeNote {
    pub id: u64,
    pub post_id: u64,
    pub body: String,
    pub model: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Post>,
}

#[factory(ChangeNote)]
pub struct ChangeNoteFactory;

impl ChangeNoteFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ChangeNote> {
        create!(ChangeNote {
            post: Post::factory(),
            body: format!("- {}", fake.sentence()),
            model: "fake",
        })
    }
}
