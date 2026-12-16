use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create a user who can sign in and manage the watchlist.
///
/// The password is always asked for with hidden input, so it never ends up in shell history.
#[command("user:create")]
pub async fn create_user(
    /// The user's name.
    #[arg(long)]
    name: Option<String>,
    /// The user's email address.
    #[arg(long)]
    email: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let name = match name {
        Some(name) => name,
        None => console.ask("What is the user's name?").required(true).await?,
    };
    let email = match email {
        Some(email) => email,
        None => console.ask("What is their email address?").required(true).await?,
    };
    let email = email.trim().to_lowercase();

    if !looks_like_email(&email) {
        console.error(format!("`{email}` is not a valid email address."));
        return Ok(1);
    }

    if User::query().filter(User::email.eq(&email)).exists().await? {
        console.error(format!("A user with the email `{email}` already exists."));
        return Ok(1);
    }

    let password = console
        .password("Choose a password")
        .required(true)
        .validate(|password: &String| {
            if password.chars().count() >= 8 {
                Ok(())
            } else {
                Err("Use at least eight characters.")
            }
        })
        .await?;
    let confirmation = console.password("Confirm the password").required(true).await?;

    if password != confirmation {
        console.error("The passwords don't match.");
        return Ok(1);
    }

    create!(User {
        name: name.trim(),
        email: &email,
        password: &password,
    })
    .await?;

    console.success(format!("Created {email}. They can now sign in at /login."));

    Ok(0)
}

fn looks_like_email(email: &str) -> bool {
    match email.split_once('@') {
        Some((local, domain)) => {
            !local.is_empty() && !domain.is_empty() && !domain.contains('@') && !email.contains(char::is_whitespace)
        }
        None => false,
    }
}
