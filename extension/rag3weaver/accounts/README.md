# rag3weaver-accounts

Product accounts for a host: sign-in with an OpenID Connect provider (Google first) by the authorization code with
PKCE S256, ID tokens verified locally against the provider's keys, and sessions that keep only the SHA-256 of a
256-bit token in a `__Host-` cookie.

The crate depends on no database and no HTTP server. A host builds one `AuthEntry` from an `AuthConfig` and three
capabilities, then hands it each request under `/auth/`:

```rust
let entry = AuthEntry::new(config, Box::new(my_repository), Box::new(HttpsOidc::default()), Box::new(my_secrets))?;
let answer = entry.answer(method, path_and_query, cookie_header, origin_header, user_agent, now_ms);
// answer.status, answer.headers (Set-Cookie, Location, CORS…), answer.body (JSON)
```

- `AccountRepository`: where accounts, identities and sessions live (four methods). rag3weaver supplies one on a
  rag3db base declared by its `accounts` template (`rag3weaver::accounts::BackendAccounts`).
- `OidcTransport`: how the provider is reached; `HttpsOidc` (feature `https`, on by default) is bounded to ten
  seconds and 256 KiB, without redirects. It blocks: an async server calls `answer` off its executor.
- `SecretSource`: where the client secret and the cookie signing key come from; `FileSecrets` reads a JSON file
  that belongs to the host's user and no one else (Unix).

The routes, the policy file (`auth.json`) and the cookie rules are described in rag3weaver's
`docs/product-accounts.md`. The feature `test-support` exposes `tests::for_host()`, an entry on a fake provider, for
a host's own witnesses.
