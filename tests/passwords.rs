use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_reach_the_password_settings(app: Application) {
    app.get("/settings/password").await.assert_redirect_to("/login");
    app.put("/settings/password")
        .form([
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn the_password_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Password");

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "old-password"),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_to("/settings/password");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "old-password")])
        .await
        .assert_guest();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "brand-new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_current_password_must_be_correct(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "not-my-password"),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "old-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_new_password_must_be_confirmed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "old-password"),
            ("password", "brand-new-password"),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}
