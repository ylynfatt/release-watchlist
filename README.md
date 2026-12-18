<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Release Watchlist

This app shows the latest GitHub release for each repository on a watchlist. Visit `/releases` to see the list.

### Home page

The home page at `/` explains what the app does and shows how many repositories are watched. It also lists the 3 newest releases across the watchlist, marking any from the last 7 days as **New**, and links to the full watchlist and the Atom feed. It loads releases through the same 5-minute cache as the watchlist.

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

Once signed in, the form at the top of `/releases` adds a GitHub repository to the watchlist. Enter it as `owner/repo`, for example `laravel/rust`, and choose **Add repository**. A note under the form confirms it, for example "Now watching laravel/rust."

- Only the `owner/repo` form is accepted. A bare owner, a full GitHub URL, or a name ending in `/.` or `/..` is sent back with an error under the field.
- The name is lower-cased before it's saved, so `Laravel/Rust` and `laravel/rust` are the same repository. Adding a repository that's already on the list doesn't add it again; a note under the form says you're already watching it.
- Before saving, the app checks with GitHub that the repository exists. If GitHub says it doesn't, or it's private and the token can't see it, the form shows "We couldn't find that repository on GitHub." If GitHub can't be reached or answers with an error (including a rate limit), the repository isn't saved and the form asks you to try again, so nothing unverified ends up on the list.
- Repositories are stored in the `watched_repositories` table and listed alphabetically.

### Removing a repository

Each row has a **×** button that stops watching that repository. It deletes the repository from the list and clears its cached release, so adding it again later fetches the latest release fresh.

### How releases are loaded

For each repository the page asks the GitHub API for the latest release and caches the answer for 5 minutes. If GitHub can't be reached, or the repository has no releases, its row shows "Release unavailable" and the other rows still load.

Releases with notes have a collapsed **Release notes** section under the row. The notes come from the same GitHub response and are rendered from Markdown with any raw HTML escaped and unsafe links such as `javascript:` removed.

Without a token, GitHub allows 60 API requests an hour, which runs out at around 5 watched repositories. To raise the limit to 5,000 requests an hour, create a [personal access token](https://github.com/settings/personal-access-tokens) (no extra permissions are needed for public repositories) and add it to `.env`:

```sh
GITHUB_TOKEN=github_pat_...
```

### Repository pages

Each repository's name on `/releases` links to its own page at `/repositories/{id}`, which lists its 10 most recent releases with their dates, links to GitHub, pre-release labels and release notes. Like the latest releases, the list is cached for 5 minutes, and removing a repository clears it.

### Atom feed

`/releases.atom` is an Atom feed of each watched repository's latest release, newest first, with the release notes as each entry's content. It's public, like `/releases`, and the page links to it so feed readers can find it.

### Release notifications

Every 15 minutes, a scheduled task checks each watched repository and emails every user when its latest release has a new tag. Each release is announced once. The first check of a newly added repository only records its current release, so adding a repository doesn't announce a release that was already out.

The emails go on the queue, so two processes need to run:

```sh
laravel schedule:work   # runs scheduled tasks; on a server, run `schedule:run` from cron every minute
laravel queue:work      # sends the queued emails
```

Locally, `MAIL_MAILER=log` writes the emails to the log instead of sending them.

### Running the tests

```sh
cargo test
```

The tests fake GitHub's responses and the notifications, so they don't need network access or send real email.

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
