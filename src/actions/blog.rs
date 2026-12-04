use std::path::{Path, PathBuf};

use laravel::model::{create, update};
use laravel::time::{Timestamp, civil};
use serde::Deserialize;

use laravel::db::Json;

use crate::models::{Faq, Post, PostStatus, Tag, User};

#[derive(Debug, Default, PartialEq)]
pub struct ImportSummary {
    pub created: usize,
    pub updated: usize,
    pub drafts: usize,
}

#[derive(Deserialize)]
struct Frontmatter {
    title: String,
    date: String,
    excerpt: Option<String>,
    image: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    faq: Vec<Faq>,
}

struct Entry {
    slug: String,
    frontmatter: Frontmatter,
    body: String,
}

/// Upsert every post in an astro-and-zapier-chat checkout, keyed by the filename slug the live blog uses...
pub async fn import(checkout: &Path) -> laravel::Result<ImportSummary> {
    let author = User::first_where(User::email.eq(User::OWNER_EMAIL))
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("{} must exist; run `owner:create` first", User::OWNER_EMAIL)))?;

    let mut summary = ImportSummary::default();

    for path in post_files(checkout).await? {
        let entry = read_entry(&path).await?;

        if entry.frontmatter.draft {
            summary.drafts += 1;
        }

        match Post::first_where(Post::slug.eq(&entry.slug)).await? {
            Some(post) => {
                save(post, &author, entry).await?;
                summary.updated += 1;
            }
            None => {
                let post = create!(Post {
                    user: &author,
                    title: entry.frontmatter.title.as_str(),
                    slug: entry.slug.as_str(),
                    ai_tagged_at: laravel::now(),
                })
                .await?;
                save(post, &author, entry).await?;
                summary.created += 1;
            }
        }
    }

    Ok(summary)
}

async fn save(mut post: Post, author: &User, entry: Entry) -> laravel::Result<()> {
    let Entry { frontmatter, body, .. } = entry;

    let status = if frontmatter.draft {
        PostStatus::Draft
    } else {
        PostStatus::Published
    };
    let published_at = published_at(&frontmatter.date)?;

    update!(post {
        user_id: author.id,
        title: frontmatter.title,
        excerpt: frontmatter.excerpt,
        body: Some(body),
        cover_image: frontmatter.image,
        faq: Json(frontmatter.faq),
        status,
        published_at: Some(published_at),
    })
    .await?;

    let mut tag_ids = Vec::new();

    for name in frontmatter.tags.iter().filter(|name| !name.trim().is_empty()) {
        tag_ids.push(Tag::named(name).await?.id);
    }

    post.tags().sync(&tag_ids).await?;

    Ok(())
}

async fn post_files(checkout: &Path) -> laravel::Result<Vec<PathBuf>> {
    let directory = checkout.join("src/content/posts");
    let mut entries = tokio::fs::read_dir(&directory)
        .await
        .map_err(|error| laravel::Error::msg(format!("cannot read {}: {error}", directory.display())))?;
    let mut files = Vec::new();

    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();

        if path.extension().is_some_and(|extension| extension == "md") {
            files.push(path);
        }
    }

    files.sort();

    Ok(files)
}

async fn read_entry(path: &Path) -> laravel::Result<Entry> {
    let source = tokio::fs::read_to_string(path).await?;
    let (yaml, body) = split_frontmatter(&source)
        .ok_or_else(|| laravel::Error::msg(format!("{} has no frontmatter", path.display())))?;
    let frontmatter =
        serde_yaml_ng::from_str(yaml).map_err(|error| laravel::Error::msg(format!("{}: {error}", path.display())))?;
    let slug = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| laravel::Error::msg(format!("{} has no usable filename", path.display())))?;

    Ok(Entry {
        slug: slug.to_owned(),
        frontmatter,
        body: body.to_owned(),
    })
}

fn split_frontmatter(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix("---\n")?;
    let end = rest.find("\n---\n")?;

    Some((&rest[..end], &rest[end + "\n---\n".len()..]))
}

fn published_at(date: &str) -> laravel::Result<Timestamp> {
    let date: civil::Date = date.trim().parse()?;

    Ok(date.at(0, 0, 0, 0).in_tz("UTC")?.timestamp())
}
