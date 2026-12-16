use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_creates_a_user_who_can_sign_in(app: Application) {
    app.command("user:create")
        .expects_question("What is the user's name?", "Taylor")
        .expects_question("What is their email address?", "Taylor@Example.com")
        .expects_password("Choose a password", "secret-password")
        .expects_password("Confirm the password", "secret-password")
        .await
        .assert_successful()
        .assert_error_output_contains("Created taylor@example.com.");

    app.assert_database_has("users", json!({ "name": "Taylor", "email": "taylor@example.com" }))
        .await;
    app.assert_database_missing("users", json!({ "password": "secret-password" }))
        .await;

    app.post("/login")
        .form([("email", "taylor@example.com"), ("password", "secret-password")])
        .await
        .assert_redirect_to("/releases")
        .assert_authenticated();
}

#[laravel::test]
async fn the_name_and_email_can_be_passed_as_options(app: Application) {
    app.command_args([
        "user:create",
        "--name",
        "Taylor Otwell",
        "--email",
        "taylor@example.com",
    ])
    .expects_password("Choose a password", "secret-password")
    .expects_password("Confirm the password", "secret-password")
    .await
    .assert_successful();

    app.assert_database_has(
        "users",
        json!({ "name": "Taylor Otwell", "email": "taylor@example.com" }),
    )
    .await;
}

#[laravel::test]
async fn it_refuses_an_email_that_is_already_taken(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;
    let existing = User::query().first().await?.expect("a user exists");

    app.command_args([
        "user:create",
        "--name",
        "Taylor",
        "--email",
        &existing.email.to_uppercase(),
    ])
    .await
    .assert_failed()
    .assert_error_output_contains("already exists");

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn it_refuses_an_invalid_email(app: Application) {
    app.command_args(["user:create", "--name", "Taylor", "--email", "not-an-email"])
        .await
        .assert_failed()
        .assert_error_output_contains("not a valid email address");

    app.assert_database_empty("users").await;
}

#[laravel::test]
async fn it_refuses_passwords_that_do_not_match(app: Application) {
    app.command_args(["user:create", "--name", "Taylor", "--email", "taylor@example.com"])
        .expects_password("Choose a password", "secret-password")
        .expects_password("Confirm the password", "different-password")
        .await
        .assert_failed()
        .assert_error_output_contains("don't match");

    app.assert_database_empty("users").await;
}
