use app::models::{Post, User};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;

fn app_with_demo_password() -> Application {
    app::testing::configure()
        .with_env("DEMO_PASSWORD", "secret-demo")
        .create()
}

#[laravel::test(app = app_with_demo_password)]
async fn the_demo_seeder_creates_a_working_login(app: Application) -> laravel::Result<()> {
    app.seed(seeders::demo).await;

    let author = User::first_where(User::email.eq("demo@example.com"))
        .await?
        .expect("demo user");

    app.post("/login")
        .form([("email", author.email.as_str()), ("password", "secret-demo")])
        .await
        .assert_authenticated_as(&author);

    Ok(())
}

#[laravel::test(app = app_with_demo_password)]
async fn the_demo_seeder_retires_the_placeholder_posts(_app: Application) -> laravel::Result<()> {
    seeders::demo().await?;
    let author = User::first_where(User::email.eq("demo@example.com"))
        .await?
        .expect("demo user");
    create!(Post::factory() { user: &author, title: "Tests are the contract" }).await?;
    create!(Post::factory() { user: &author, title: "Queues keep requests fast" }).await?;
    create!(Post::factory() { user: &author, title: "A real post" }).await?;

    seeders::demo().await?;
    seeders::demo().await?;

    assert_eq!(Post::query().count().await?, 1);
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}
