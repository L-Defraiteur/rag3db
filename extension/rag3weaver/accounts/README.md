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

`AuthEntry::open_session(account_id, user_agent, now_ms)` opens a session for an existing account by the host's own
decision (an Admin key's entry): the same token, cookie and bounds as a sign-in's. The repository keeps it by
`AccountRepository::open_session`; one that does not offer it refuses with `open_session_unsupported`.
`MemorySecrets` holds secrets the host gives in memory.

The routes, the policy file (`auth.json`) and the cookie rules are described in rag3weaver's
`docs/product-accounts.md`. The feature `test-support` gives a host what its own witnesses need, with its own policy and store:
`tests::FakeOidc` (a fake provider that signs, by the provider's declared algorithm, an ID token for the person named
by `person(subject, email)`), `tests::MemoryStore` (accounts and sessions in memory), and `tests::sign_in(entry,
provider, return_to, user_agent, now_ms)`, which plays start and callback as a browser would. `tests/host_kit.rs` is
the example. `tests::for_host()` stays: a ready entry on the crate's own test policy.
