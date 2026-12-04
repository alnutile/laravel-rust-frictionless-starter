use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_creates_the_owner_with_a_working_temporary_password(app: Application) -> laravel::Result<()> {
    let result = app.command("owner:create").await;
    result.assert_successful();

    let password = result
        .output()
        .lines()
        .find_map(|line| line.trim().strip_prefix("Temporary password: "))
        .expect("the temporary password is printed")
        .to_owned();
    let owner = User::first_where(User::email.eq(User::OWNER_EMAIL))
        .await?
        .expect("owner account");

    assert_eq!(owner.name, "Alfred Nutile");
    assert!(password.len() >= 24);

    app.post("/login")
        .form([("email", User::OWNER_EMAIL), ("password", password.as_str())])
        .await
        .assert_redirect_to("/dashboard/posts")
        .assert_authenticated_as(&owner);

    Ok(())
}

#[laravel::test]
async fn it_moves_the_demo_authors_posts_to_the_owner(app: Application) -> laravel::Result<()> {
    let demo = create!(User::factory() { email: User::DEMO_EMAIL, password: "demo-password" }).await?;
    let stranger = User::factory().create().await?;
    Post::factory().for_(Post::user, &demo).count(3).create().await?;
    let theirs = Post::factory().for_(Post::user, &stranger).create().await?;

    app.command("owner:create")
        .await
        .assert_successful()
        .assert_error_output_contains("Moved 3 posts");

    let owner = User::first_where(User::email.eq(User::OWNER_EMAIL))
        .await?
        .expect("owner account");

    assert_eq!(Post::query().filter(Post::by(&owner)).count().await?, 3);
    assert_eq!(Post::query().filter(Post::by(&demo)).count().await?, 0);
    assert_eq!(Post::find_or_fail(theirs.id).await?.user_id, stranger.id);

    app.post("/login")
        .form([("email", User::DEMO_EMAIL), ("password", "demo-password")])
        .await
        .assert_authenticated_as(&demo);

    Ok(())
}

#[laravel::test]
async fn running_it_again_keeps_the_owners_password(app: Application) -> laravel::Result<()> {
    let owner = create!(User::factory() { email: User::OWNER_EMAIL, password: "changed-by-alfred" }).await?;

    app.command("owner:create")
        .await
        .assert_successful()
        .assert_output_missing("Temporary password");

    assert_eq!(User::query().count().await?, 1);

    app.post("/login")
        .form([("email", User::OWNER_EMAIL), ("password", "changed-by-alfred")])
        .await
        .assert_authenticated_as(&owner);

    Ok(())
}
