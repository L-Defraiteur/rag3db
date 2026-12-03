# Secret fields and authenticated envelopes

A field declared as `{"type":"secret"}` is encrypted before a catalog write
enters its queue. Its JSON Schema remains a standard string schema. For example:

```json
{
  "fields": {
    "name": {"type":"string", "isContent":true},
    "value": {"type":"secret"}
  },
  "hashsafe": ["name"],
  "signals": []
}
```

A Secret is never an identity, title, indexed content, link, closed vocabulary
or `rawOf` original. Nested Secrets, derived Secret entities, Secret relation
properties and file mirrors of Secret entities are explicitly unsupported.
This prevents an unsupported path silently persisting plaintext. Existing
plaintext columns are not automatically migrated: a typed Secret read refuses
such a value.

## Key provider

The first provider reads `RAG3WEAVER_MASTER_KEY_FILE` for a write. It must name
a canonical absolute regular file, owned by the process user, exactly 32 bytes
and mode 0600, outside Git trees. Symlinks and hardlinks are refused. No key is
generated automatically and there is no plaintext fallback. Provisioning real
keys and their backup remains an operator action.

Normal typed reads need no master key. They return an object containing a
`secret://fields/…` handle, `last4`, and the envelope format version `v`.
For values of at most four characters, `last4` is empty to avoid returning the
whole secret. The handle is opaque; this change does not add host resolution,
command injection, reveal APIs, rotation, migrations or a complete audit.
Raw database access is privileged and can see ciphertext envelopes.

## Shared primitive

`secret_fields::Envelope::seal(plaintext, aad, dek)` and `open(aad, dek)` use a
caller-owned 32-byte data key. XChaCha20-Poly1305 uses a fresh random 24-byte
nonce. `KeyWrapper` separates `key_id`, `wrap`, and `unwrap` from the value
cipher. `seal_wrapped` generates a fresh random data key per value; the first
wrapper is `FileKeyWrapper`. A vault can supply a different wrapper or its own
data-key lifetime without changing the value cipher.

Persisted field envelopes include `v`, `key_id`, `nonce`, `dek_wrapped`,
`ciphertext`, the field address, a random immutable generation and `last4`.
Associated data authenticates the format, organization, project, entity, row
UUID, field, generation and `last4`. An internal sink authenticates a carried
envelope at its actual destination before accepting it. Public catalog input
is always treated as plaintext, never as a caller-authorized envelope.

The file wrapper also offers `fingerprint`: HMAC-SHA256 with a domain-separated
key derived from the master. It is not an unkeyed hash of the secret. Its key
identifier is a fingerprint of the master, not of a field value. Keys held by
the wrapper and temporary data keys are zeroized on drop. A caller of `open`
owns the returned plaintext and its lifetime.

The cipher uses [RustCrypto chacha20poly1305](https://docs.rs/chacha20poly1305/0.10.1/chacha20poly1305/).
System randomness uses [getrandom](https://docs.rs/getrandom/0.3.4/getrandom/fn.fill.html).
Only synthetic, temporary keys are used by the tests.

## Coexisting with Money

A Money field and a Secret string field may share an entity. Money keeps its
native `currency`/`minor` Struct and the field's declared currency and scale.
Its values are validated before Secret sealing and before writes; there is no
implicit conversion through JSON text. A rejected Money value or a missing key
must not replace the record's existing exact units or ciphertext. This does not
introduce a generic `Secret<T>` field constructor.
