# Merged forwards, attachments and images

## Merged forwards (合并转发)

The outer type-19 message (`content.MergedMessages`) carries only a title/preview. `forward` parses every nested `recorditem` → `datalist/dataitem` and checks the declared item count.

```bash
wxread query '<exact-talker>' --no-server --since <s> --until <s> --format json > "$OUT/query.json" 2> "$OUT/query.log"
wxread forward --results "$OUT/query.json" --index 0
wxread assets  --results "$OUT/query.json" --index 0 \
  --rec-dir '<account>/msg/attach/<chat-hash>/<YYYY-MM>/Rec/<folder>' --output "$OUT/assets"
```

- `--index` is zero-based within that file's `items`. Select the merged record itself, never a search hit or snippet: search results lack `raw_xml` and are rejected.
- `<chat-hash>` is `md5(talker)`. `assets` refuses a Rec folder from another chat or account, and an output inside the WeChat account or a non-empty output directory.
- Find the Rec folder from the record's month and an exact file attachment name under `F/<item-index>/`. Several records can share a month.
- Item types: `1` text, `8` file (`F/<i>/<name>`), `2` image (`Img/<i>`, thumbnail `Img/<i>_t`), `4` video (`V/<i>.mp4`). Anything else, including nested-forward layouts such as `Img/0_4`, is reported `unsupported`.
- Files and videos must match `fullmd5`/`datasize` exactly. Images are decrypted (account-derived V2 key and XOR tail), fully decoded and reported with dimensions.
- If only `Img/<i>_t` exists, the original was never downloaded: ask the user to open the record in WeChat, then rerun. Never deliver a thumbnail as the original.
- Some images decode correctly but differ from the forwarded metadata. After confirming the Rec folder through another exact attachment and inspecting the image, `--accept-local-image-variant` exports them labeled `local-image-variant`. Never call these byte-identical originals.
- Output: numbered files, `manifest.json` (per-item status, SHA-256, dimensions, errors) and `conversation.md`. Exit code 2 means at least one item failed or is unsupported; the report still lists everything.

## Loose images and wxgf

```bash
wxread decode-image '<file.dat-or-directory>' -d '<account-dir>' -o '<new-private-output>'
```

- `-d` derives the AES key and the XOR tail key (`uin & 0xff`) from the account.
- wxgf payloads are HEVC; decoding anchors on the VPS NAL unit (`00 00 00 01 40 01`), never the first start code, and needs ffmpeg.
- `decode-image` writes the raw `.wxgf` with a warning when transcoding fails. Count those as failures. `assets` instead fails the item, and on success keeps the `.wxgf` beside a lossless PNG.
- PNG preserves decoded pixels, not the original compressed bytes or all wxgf metadata. A JPEG is a derivative: label quality and keep the source.
- Unsupported: animation fidelity, HDR/colour-profile fidelity, nested forwarded media, voice transcription, Moments.

## Batch matching guidance

- A `_t` thumbnail maps to the same basename full image in the same directory. Keep thumbnail ID, day, source name, full-image hash and output path linked.
- Verify the full image is larger than its thumbnail and visually consistent with it (compare after resizing only for the check). Attachment identity does not establish what the image shows.
- Report exact successes, failures, missing originals and coverage. Visually inspect samples and outliers for orientation, corruption and colour shifts. Decoding and uploading are separate outcomes.
