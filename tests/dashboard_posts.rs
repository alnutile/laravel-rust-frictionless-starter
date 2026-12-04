use app::jobs::TagContentJob;
use app::models::{Post, Tag, User};
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_log_in(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get("/dashboard/posts").await.assert_redirect_to("/login");
    app.get("/dashboard/posts/create").await.assert_redirect_to("/login");
    app.post("/dashboard/posts")
        .form([("title", "Sneaky")])
        .await
        .assert_redirect_to("/login");
    app.get(format!("/dashboard/posts/{}/edit", post.id))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/dashboard/posts/{}", post.id))
        .form([("title", "Hijacked")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("posts", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_dashboard_lists_only_the_users_own_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    create!(Post::factory() { user: &author, title: "Mine" }).await?;
    create!(Post::factory() { title: "Someone else's" }).await?;

    app.get("/dashboard/posts")
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard/Posts/Index")
        .has_count("posts", 1)
        .equals("posts.0.title", "Mine");

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_tagged_post(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    app.post("/dashboard/posts")
        .acting_as(&user)
        .form([
            ("title", "My First Post"),
            ("excerpt", "A short summary."),
            ("body", "Hello there."),
            ("tags", "Rust, Laravel"),
        ])
        .await
        .assert_redirect();

    let post = Post::first_where(Post::slug.eq("my-first-post"))
        .await?
        .expect("post was created");

    assert_eq!(post.user_id, user.id);
    assert_eq!(post.tags().count().await?, 2);
    queue.assert_not_pushed::<TagContentJob>();

    Ok(())
}

#[laravel::test]
async fn posts_saved_without_tags_are_queued_for_ai_tagging(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    app.post("/dashboard/posts")
        .acting_as(&user)
        .form([("title", "Untagged Thoughts"), ("tags", "")])
        .await
        .assert_redirect();

    queue.assert_pushed_where::<TagContentJob>(|job| job.post.title == "Untagged Thoughts");

    Ok(())
}

#[laravel::test]
async fn a_title_is_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/dashboard/posts")
        .acting_as(&user)
        .form([("title", ""), ("body", "No title")])
        .await
        .assert_invalid(&["title"]);

    app.assert_database_empty("posts").await;

    Ok(())
}

#[laravel::test]
async fn new_posts_cannot_be_assigned_to_another_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let victim = User::factory().create().await?;
    let queue = queue::fake();

    app.post("/dashboard/posts")
        .acting_as(&user)
        .form([("title", "Mine"), ("user_id", &victim.id.to_string()), ("tags", "x")])
        .await
        .assert_redirect();

    app.assert_database_has("posts", json!({ "title": "Mine", "user_id": user.id }))
        .await;
    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn owners_can_edit_their_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &author).create().await?;
    let tag = create!(Tag::factory() { name: "Rust", slug: "rust" }).await?;
    post.tags().attach(&tag).await?;

    app.get(format!("/dashboard/posts/{}/edit", post.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard/Posts/Edit")
        .equals("post.id", post.id)
        .equals("tags", "Rust");

    Ok(())
}

#[laravel::test]
async fn owners_can_update_their_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &author).create().await?;

    app.put(format!("/dashboard/posts/{}", post.id))
        .acting_as(&author)
        .form([("title", "Updated Title"), ("body", "New body"), ("tags", "news")])
        .await
        .assert_redirect_to(format!("/dashboard/posts/{}/edit", post.id));

    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.title, "Updated Title");
    assert_eq!(post.body.as_deref(), Some("New body"));

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_see_edit_or_delete_a_post(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() { title: "Original" }).await?;
    let stranger = User::factory().create().await?;

    app.get(format!("/dashboard/posts/{}/edit", post.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    app.put(format!("/dashboard/posts/{}", post.id))
        .acting_as(&stranger)
        .form([("title", "Hijacked")])
        .await
        .assert_not_found();

    app.delete(format!("/dashboard/posts/{}", post.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert_eq!(Post::find_or_fail(post.id).await?.title, "Original");

    Ok(())
}

#[laravel::test]
async fn owners_can_delete_their_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &author).create().await?;

    app.delete(format!("/dashboard/posts/{}", post.id))
        .acting_as(&author)
        .await
        .assert_redirect_to("/dashboard/posts");

    app.assert_model_missing(&post).await;

    Ok(())
}
