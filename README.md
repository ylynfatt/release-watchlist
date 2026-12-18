<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Release Watchlist

This app shows the latest GitHub release for each repository on a watchlist. Visit `/releases` to see the list.

### Signing in

Anyone can view `/releases`, but only signed-in users can add or remove repositories. Guests see the list without the form or the remove buttons, and a **Sign in** link at the top of the page goes to `/login`. Failed sign-in attempts are limited to 5 a minute per email and IP address.

There's no public registration. Locally, the default seeder creates a user you can sign in with:

```sh
laravel db:seed
```

Then sign in as `test@example.com` with the password `password`.

#### Creating a user

On a deployed copy, don't use the seeder, since its password is public. Create users with the `user:create` command instead:

```sh
laravel user:create --name "Taylor Otwell" --email taylor@example.com
```

Leave out `--name` or `--email` and the command asks for them. It always asks for the password, with hidden input, and asks you to type it again to confirm. Passwords need at least 8 characters. The command refuses an invalid email address or one that already has a user. Because it needs someone to type the password, it has to be run in an interactive terminal.

### Adding a repository

Once signed in, the form at the top of `/releases` adds a GitHub repository to the watchlist. Enter it as `owner/repo`, for example `laravel/rust`, and choose **Add repository**.

- Only the `owner/repo` form is accepted. A bare owner, a full GitHub URL, or a name ending in `/.` or `/..` is sent back with an error under the field.
- The name is lower-cased before it's saved, so `Laravel/Rust` and `laravel/rust` are the same repository. Adding a repository that's already on the list does nothing.
- Repositories are stored in the `watched_repositories` table and listed alphabetically.

### Removing a repository

Each row has a **×** button that stops watching that repository. It deletes the repository from the list and clears its cached release, so adding it again later fetches the latest release fresh.

### How releases are loaded

For each repository the page asks the GitHub API for the latest release and caches the answer for 5 minutes. If GitHub can't be reached, or the repository has no releases, its row shows "Release unavailable" and the other rows still load.

Without a token, GitHub allows 60 API requests an hour, which runs out at around 5 watched repositories. To raise the limit to 5,000 requests an hour, create a [personal access token](https://github.com/settings/personal-access-tokens) (no extra permissions are needed for public repositories) and add it to `.env`:

```sh
GITHUB_TOKEN=github_pat_...
```

### Part 4 release alerts

Set `WATCHLIST_ALERT_EMAIL` in `.env` to a user in your watchlist database, and keep `MAIL_MAILER=log` to preview mail locally. For a fresh SQLite database, run `laravel migrate`, `laravel db:seed` for the local test account, and `laravel db:seed watchlist` for the starter repos.

```sh
RUST_LOG=info laravel watchlist:check-releases
laravel schedule:list
RUST_LOG=info laravel schedule:work
```

The first successful check records the latest tag. A later check logs an email when that tag changes. Keep `CACHE_STORE=database` so scheduled runs share an overlap lock.

### Running the tests

```sh
cargo test --test watchlist --test release_notifications
```

The tests fake GitHub's responses, so they don't need network access.

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
