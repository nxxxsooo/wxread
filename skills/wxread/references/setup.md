# Setup, accounts, keys and private output

## Locations

| Item | macOS | Linux |
|---|---|---|
| Keys | `~/Library/Application Support/wxread/config/keys.toml` | `~/.config/wxread/keys.toml` |
| Hidden-contact rules | `settings.toml` beside the keys | same |
| Capture log, Frida venv, WeChat copy | `~/Library/Application Support/wxread/` | none |

`wxread paths` prints the actual paths.

## Access denied (macOS)

If `wxread status` prints `Accounts: access denied`, the error names the app that needs permission. macOS checks the app that launched the process, which may differ from the terminal.

1. Ask the user to grant that app Full Disk Access in System Settings > Privacy & Security.
2. Restart that app and rerun `wxread status`.
3. If access was already granted, the app may have been updated while running; restart it.

`Accounts: (none found)` means the directory was readable and holds no accounts.

## One-shot queries

```bash
umask 077
OUT=$(mktemp -d)
wxread contacts --no-server --search '联系人' --limit 20 --format json > "$OUT/contacts.json" 2> "$OUT/contacts.log"
wxread query '<resolved-exact-talker>' --no-server --limit 20 --format json > "$OUT/query.json" 2> "$OUT/query.log"
```

- With several accounts, pass `--account <id>` on every command.
- `--no-server` avoids reusing a running service bound to another account.
- `--since` and `--until` are Unix seconds and both inclusive. Convert dates in the user's time zone; for one day pass the next midnight minus one second as `--until`.
- To read a synced copy, pass `-d <account-dir>`: the folder that contains `db_storage`.

## Keys

`wxread status` shows `key ✅` when a key is stored. If it is missing or no longer works, follow [capture.md](capture.md). Keys never go in command arguments, logs or chat.
