use app::models::{Post, PostStatus, User};
use app::seeders;
use laravel::testing::prelude::*;

fn app_with_demo_password() -> Application {
    app::testing::configure()
        .with_env("DEMO_PASSWORD", "secret-demo")
        .create()
}

#[laravel::test(app = app_with_demo_password)]
async fn the_demo_seeder_creates_a_login_posts_and_an_ai_draft(app: Application) -> laravel::Result<()> {
    app.seed(seeders::demo).await;

    let author = User::first_where(User::email.eq("demo@example.com"))
        .await?
        .expect("demo user");
    let published = Post::query().filter(Post::is_published()).count().await?;
    let drafts = Post::query()
        .filter(Post::status.eq(PostStatus::Draft) & Post::ready_for_ai.eq(true))
        .count()
        .await?;

    assert_eq!(published, 3);
    assert_eq!(drafts, 1);

    app.post("/login")
        .form([("email", author.email.as_str()), ("password", "secret-demo")])
        .await
        .assert_authenticated_as(&author);

    Ok(())
}

#[laravel::test(app = app_with_demo_password)]
async fn the_demo_seeder_can_run_twice(_app: Application) -> laravel::Result<()> {
    seeders::demo().await?;
    seeders::demo().await?;

    assert_eq!(Post::query().count().await?, 4);

    Ok(())
}
