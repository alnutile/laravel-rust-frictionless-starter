use app::models::{Post, User};
use laravel::http::client::Attachment;
use laravel::storage::{self, FakeDisk};
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

fn app_with_bucket() -> Application {
    app::testing::configure()
        .with_env("AWS_BUCKET", "dailyai-uploads")
        .create()
}

fn app_without_bucket() -> Application {
    app::testing::configure().with_env("AWS_BUCKET", "").create()
}

async fn stored(disk: &FakeDisk) -> laravel::Result<Vec<String>> {
    disk.all_files("uploads").try_collect().await
}

fn uploaded_path(url: &str) -> String {
    url.strip_prefix('/').expect("a root-relative url").to_owned()
}

#[laravel::test(app = app_with_bucket)]
async fn guests_cannot_upload(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;

    app.post("/dashboard/uploads")
        .header("accept", "application/json")
        .attach("image", Attachment::fake_image("cover.png", 64, 64))
        .await
        .assert_unauthorized();

    assert!(stored(&disk).await?.is_empty());

    Ok(())
}

#[laravel::test(app = app_with_bucket)]
async fn signed_in_users_can_upload_an_image(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let user = User::factory().create().await?;

    let response = app
        .post("/dashboard/uploads")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("image", Attachment::fake_image("cover.png", 64, 64))
        .await;
    response.assert_ok();

    let url = response.json()["url"].as_str().expect("url").to_owned();

    assert!(url.starts_with("/uploads/") && url.ends_with(".png"), "{url}");
    disk.assert_exists(&uploaded_path(&url)).await;

    app.get(&url)
        .await
        .assert_ok()
        .assert_header_contains("content-type", "image/png");

    Ok(())
}

#[laravel::test(app = app_with_bucket)]
async fn files_that_are_not_images_are_rejected(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let user = User::factory().create().await?;

    for attachment in [
        Attachment::from_data("not really a picture", "notes.png"),
        Attachment::from_data(b"%PDF-1.7\n".to_vec(), "paper.pdf"),
        Attachment::from_data(b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>".to_vec(), "logo.svg"),
        Attachment::from_data([b"BM".as_slice(), &[0; 64]].concat(), "old.bmp"),
    ] {
        app.post("/dashboard/uploads")
            .acting_as(&user)
            .header("accept", "application/json")
            .attach("image", attachment)
            .await
            .assert_unprocessable()
            .assert_json_missing_path("url");
    }

    assert!(stored(&disk).await?.is_empty());

    Ok(())
}

#[laravel::test(app = app_with_bucket)]
async fn images_over_five_megabytes_are_rejected(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let user = User::factory().create().await?;
    let mut oversized = PNG_SIGNATURE.to_vec();
    oversized.resize(5 * 1024 * 1024 + 1, 0);

    let response = app
        .post("/dashboard/uploads")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("image", Attachment::from_data(oversized, "huge.png"))
        .await;
    response.assert_unprocessable();

    let message = response.json()["errors"]["image"][0]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(message.contains("5120"), "{message}");
    assert!(stored(&disk).await?.is_empty());

    Ok(())
}

#[laravel::test(app = app_without_bucket)]
async fn uploads_are_off_without_a_bucket(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/dashboard/uploads")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("image", Attachment::fake_image("cover.png", 64, 64))
        .await;
    response.assert_unprocessable();

    let message = response.json()["errors"]["image"][0]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(message.contains("storage bucket"), "{message}");

    app.get("/dashboard/posts/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("uploads_enabled", false);

    app.get("/uploads/anything.png").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_bucket)]
async fn the_editor_knows_uploads_are_on(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &user).create().await?;

    app.get("/dashboard/posts/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("uploads_enabled", true);

    app.get(format!("/dashboard/posts/{}/edit", post.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("uploads_enabled", true);

    Ok(())
}

#[laravel::test(app = app_with_bucket)]
async fn uploaded_images_become_the_cover_and_appear_in_the_body(app: Application) -> laravel::Result<()> {
    storage::fake("s3")?;
    let user = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &user).published().create().await?;

    let mut urls = Vec::new();
    for name in ["cover.png", "diagram.png"] {
        let response = app
            .post("/dashboard/uploads")
            .acting_as(&user)
            .header("accept", "application/json")
            .attach("image", Attachment::fake_image(name, 32, 32))
            .await;
        response.assert_ok();
        urls.push(response.json()["url"].as_str().expect("url").to_owned());
    }
    let (cover, diagram) = (&urls[0], &urls[1]);
    let body = format!("Intro.\n\n![diagram]({diagram})\n");

    app.put(format!("/dashboard/posts/{}", post.id))
        .acting_as(&user)
        .form([
            ("title", post.title.as_str()),
            ("body", body.as_str()),
            ("cover_image", cover.as_str()),
            ("tags", "news"),
        ])
        .await
        .assert_redirect();

    let saved = Post::find_or_fail(post.id).await?;
    assert_eq!(saved.cover_image.as_deref(), Some(cover.as_str()));

    app.get(format!("/posts/{}", saved.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("post.cover_image", cover.as_str())
        .satisfies("post.body_html", |html: String| {
            html.contains(&format!("src=\"{diagram}\""))
        });

    app.get(cover).await.assert_ok();
    app.get(diagram).await.assert_ok();

    Ok(())
}
