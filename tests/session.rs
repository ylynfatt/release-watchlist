use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_sign_in_page_renders(app: Application) {
    app.get("/login").await.assert_ok().assert_see("Sign in");
}

#[laravel::test]
async fn users_can_sign_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/releases")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_sign_in_with_the_wrong_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn sign_in_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await;
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn signed_in_users_are_sent_from_the_sign_in_page_to_the_watchlist(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/releases");

    Ok(())
}

#[laravel::test]
async fn users_can_sign_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/releases")
        .assert_guest();

    Ok(())
}
