# wxread-offline 0.2.0 — macOS arm64

This local build reads explicitly selected, compatible database copies. It is based on wxread v0.2.0 (`11e8bd7`) and uses its existing SQLite and SQLCipher readers.

Extract the archive and run the binary in place:

```sh
./wxread-offline --help
./wxread-offline status
./wxread-offline sessions --data-dir '/path/to/offline-copy/account'
./wxread-offline query 'conversation' --data-dir '/path/to/offline-copy/account' --format json
```

`--data-dir` must point to a copy whose account directory directly contains `db_storage`. Plaintext SQLite copies do not need a key. An encrypted copy needs its existing corresponding 32-byte key as `--key` (64 hex characters); this build does not discover, load, or save keys. It can read compatible database copies only, and does not verify compatibility with native Windows WeChat databases.

The commands are `info`, `sessions`, `contacts`, `query`, `search`, `forward` (for saved query JSON), `paths`, and `status`. Export JSON with `query --format json` and shell redirection. There is no account discovery, live monitoring, network client or server, media or attachment extraction, or bulk decrypt command. Optional visibility settings are separate from the regular app; `paths --json` shows their location.
