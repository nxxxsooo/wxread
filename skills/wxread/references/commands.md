# wxread command reference

Read [setup.md](setup.md) first for account, output, date and key rules. `wxread <command> --help` has the exact syntax.

## Query and export

Use `--format json` for analysis. `$OUT` is a new private directory prepared as in `setup.md`. Save stdout and stderr separately. With more than one account, add `--account <id>` to every command.

| Need | Command |
|---|---|
| Backend status | `wxread status` |
| Version and paths | `wxread --version`; `wxread paths --json` |
| Recent sessions | `wxread sessions --no-server --limit 10 --format json` |
| Resolve contact | `wxread contacts --no-server --search '张三' --limit 20 --format json` |
| Messages from exact contact/group | `wxread query '<exact-talker>' --no-server --limit 20 --format json` |
| Type filter | Add `--type text` (also image/voice/video/emoji/app/system/revoke) |
| Time filter | Add `--since <unix-seconds> --until <unix-seconds>` |
| Next page | Add `--limit 20 --offset 20` |
| Chronological order | Add `--order asc` (query defaults to desc) |
| Context by sequence | Add `--around-sort-seq <seq> --context 10` |
| Context by real nonzero server ID | Add `--around-server-id <id> --context 10` |
| Incremental messages | Add `--after-sort-seq <seq> --limit 20` |
| Global keyword search | `wxread search '关键词' --no-server --limit 20 --format json` |
| Export selected chat | `wxread export '<exact-talker>' -o "$OUT/chat" --all --format json` |
| Export without media | Add `--no-media`; omit `--format json` for TXT; `--show-emoji` includes emoji details |

- Convert dates with Python `datetime` and `ZoneInfo('Asia/Shanghai')`. Native since/until are **both inclusive**; for a day use next midnight minus one second.
- Name matching supports remarks/nicknames/IDs; resolve ambiguity before reading. Query accepts exact `@chatroom` IDs and `filehelper` as well as wxids.
- Anchor queries always return ascending order; `--order desc` is ignored. `--context` defaults to 50 and applies only to around-queries. Around-queries cannot combine with since/until/all; around-sort-seq, around-server-id and after-sort-seq are mutually exclusive.
- `query --all` overrides limit but caps at 20,000. Explicit pagination is required beyond that; `export --all` fetches in batches and defaults to ascending order. `--limit 0` means command default, not unlimited.
- Search uses WeChat's `message_fts.db`: Chinese per-character matching, English Porter stemming, multiple terms AND. `stats.scanned=0` indicates native FTS; positive scanned means scan fallback. Search results are snippets, not complete messages. Retrieve actual query records before analysis or forwarding; FTS IDs can be zero, so prefer talker plus sort_seq in that case.
- `export` is a local command, not one of the four auto-server query commands. It still needs explicit account selection and private output. Successful export is not proof of complete phone/cloud history.

## Hidden contacts and data quality

Settings live in `~/Library/Application Support/wxread/config/settings.toml`; account tables can define `ignore_contacts` and `ignore_tags`. Sessions/contacts/query/export/watch respect these rules. `--show-hidden` bypasses them: use only when the user explicitly requests it, never to work around `[消息已隐藏]`.

Global search does **not** apply those rules and has no show-hidden flag. Prefer scoped query plus local filtering for a named chat; do not describe global search as privacy-filtered.

Inspect exit status, diagnostics, `paging.has_more`, `stats.skipped` and shard warnings. Empty output is not proof of no messages. Check account/contact resolution, time bounds, skipped rows and database errors before retrying. Do not automatically run decrypt/key extraction or restart WeChat to repair a query. Missing/invalid keys follow `setup.md`.

## JSON contract

Query commands emit `items`, `paging` (offset, limit, returned, total, has_more) and `stats` (scanned, skipped, elapsed_ms). JSON goes to stdout, diagnostics to stderr.

| Command | Main item fields |
|---|---|
| sessions | username, display_name, optional avatar_url, summary, sort_timestamp, optional direction |
| contacts | user_name, alias, remark, nick_name, optional avatar_url, phone, labels |
| query | sort_seq, server_id, msg_type, sender, content, direction |
| search | server_id, talker, sender, snippet, hit_type; native hits may also supply sort_seq |
| timeline API | sort_seq, server_id, msg_type, sender, talker, talker_display_name, create_time, direction, snippet |

Contact `user_name` and session `username` differ. Avatars prefer small URLs, then large; absent data is omitted. For message authorship compare message `sender` to the explicitly selected account's identity (`current_account.wxid` in API health); do not infer author from a session summary.

`content` is a tagged union with a variant name as the outer key. Type-49 variants include Link (subtypes 4/5/7/92), File (6), MiniProgram (33/36), MergedMessages (19), Quote (57), Transfer (2000), RedEnvelope (2001/2003), ChannelVideo (51/63), and Pat (62). A MergedMessages query record preserves `raw_xml`; pass the saved envelope to `wxread forward`/`assets` (see `media.md`), never a search snippet or title.

## Optional media and database commands

Keep outputs private; no raw keys in shell arguments or logs.

| Need | Command |
|---|---|
| Inspect DB file | `wxread info '<db-file>'` |
| Explicit plaintext database export | `wxread decrypt --help` (also supports `--incremental`; confirm account/output before running) |
| Decode image using account derivation | `wxread decode-image '<input.dat-or-directory>' -d '<account-dir>' -o '<new-private-output>'` |
| Manual-key image decoding | `wxread media decrypt-dat --help` (do not expose a key through command arguments) |
| Extract voice as MP3 | `wxread media extract-voice --media-dir '<media-dir>' '<svr-id>' -o '<private-output.mp3>'` |
| Extract raw SILK | Same command with `--raw` and `.silk` output |
| Resolve image hardlink | `wxread media resolve-path --db '<hardlink.db>' '<md5-key>'` |
| Resolve video/file hardlink | Add `--media-type video` or `--media-type file` |
| Decode channel video | `wxread media decrypt-video '<encrypted-file>' --seed '<decimal-or-0x-seed>' -o '<private-output.mp4>'` |
| Diagnostic report | `wxread doctor` (`--fix` prints repair suggestions; do not apply SIP-disable advice) |

Voice conversion needs ffmpeg; check installation or an explicit `FFMPEG_PATH` before proposing an install. Extraction is not transcription. Raw database keys, per-database derived keys and image keys are different; Never use `key extract`/`key scan`, disable SIP, or re-sign the original WeChat app. `key recover` from the existing capture log comes first; disruptive capture requires user authorization.

## Optional HTTP API and monitoring

Only start a service or listener for a user-requested integration/monitoring task with an explicit account and lifetime. Default to loopback, not remote exposure.

- `wxread server run` starts on `127.0.0.1:9100`; confirm account selection with `--help` first. `wxread server status`, `stop`, `restart` manage it.
- A non-loopback `--host` requires `--token` and separate exposure authorization; protect credentials instead of placing them in chat/logs. Clients send `Authorization: Bearer <token>` when authentication is enabled.
- Sessions/contacts/query/search normally try the local server then fall back to direct reads. `--no-server` forces local reads; `--server-url` overrides URL, `--server-token` supplies auth, `--server-only` forbids fallback. One-shot local tasks use `--no-server` to avoid another account's service.
- `wxread watch --format json` emits NDJSON. Modes include `--poll --poll-ms 5000` and `--fsnotify`; `--show-hidden` still requires explicit authorization. Do not leave background listeners running after the requested task.
- Server run automatically refreshes its decrypted cache.

| Read-only endpoint | Main parameters |
|---|---|
| `GET /api/v1/health` | none |
| `GET /api/v1/sessions` | limit, offset, order, show_hidden |
| `GET /api/v1/contacts` | limit, offset, search, show_hidden |
| `GET /api/v1/messages` | required contact; limit, offset, since, until, type, order, around_sort_seq, around_server_id, after_sort_seq, context, show_hidden |
| `GET /api/v1/timeline` | required since/until; limit, offset, type, order, show_hidden |
| `GET /api/v1/media` | required server_id/talker; voice format ogg or mp3 |
| `GET /api/v1/search` | required q; limit, offset |
| `GET /api/v1/events` | SSE event stream |

Image responses expose `X-Wechat-Media-Quality: full|thumbnail`; prefer locally downloaded originals, and do not call a thumbnail full-size or cache it indefinitely. Retry only after the original is available. No send/reply/webhook write endpoints exist.
