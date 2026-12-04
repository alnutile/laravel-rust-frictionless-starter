use laravel::console::{Console, command};
use laravel::model::{create, update};
use laravel::str;

use crate::models::{Post, User};

/// Create Alfred's account if it's missing, then hand it the demo author's posts...
#[command("owner:create")]
async fn owner_create(console: &mut Console) -> laravel::Result<()> {
    let owner = match User::first_where(User::email.eq(User::OWNER_EMAIL)).await? {
        Some(owner) => {
            console.info(format!("{} already exists, so its password is unchanged.", owner.email));
            owner
        }
        None => {
            let password = str::password(24);
            let owner = create!(User {
                name: "Alfred Nutile",
                email: User::OWNER_EMAIL,
                password: password.as_str(),
                email_verified_at: laravel::now(),
            })
            .await?;

            console.success(format!(
                "Created {}. Change this temporary password after logging in:",
                owner.email
            ));
            console.line(format!("Temporary password: {password}"));
            owner
        }
    };

    let moved = match User::first_where(User::email.eq(User::DEMO_EMAIL)).await? {
        Some(demo) => update!(Post::query().filter(Post::by(&demo)) { user: &owner }).await?,
        None => 0,
    };

    console.success(format!(
        "Moved {moved} posts from {} to {}.",
        User::DEMO_EMAIL,
        owner.email
    ));

    Ok(())
}
