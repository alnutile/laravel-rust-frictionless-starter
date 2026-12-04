use laravel::inertia::Page;
use laravel::prelude::*;

use crate::http::handlers::posts::{self, PostFilters};
use crate::models::Tag;

pub async fn show(tag: Tag) -> laravel::Result<Page> {
    posts::index(Query(PostFilters { tag: Some(tag.slug) })).await
}
