# MemeCatch recovery — shared brief (2026-12-02)

MemeCatch (catchmeme.com) is a Korean meme dictionary. Each meme page = an editorial explainer + ONE
preview video of the meme's original scene. Owner rules (hard, non-negotiable):

1. No live video → not public. Video quality never drops: HD only (720p+; YouTube `maxresdefault.jpg` must exist).
2. Video must come from the rights holder's own channel (see "Video rules"). Reuploads, reaction videos,
   third-party compilations, fan edits, AI remakes, "정리/모음" channels → NOT allowed.
3. Facts must be checked against the source documents you actually opened. Never invent dates, names, numbers.
   If you can't verify something, leave it out.

The repo is at <repo> (read-only for you — do NOT edit repo files, do NOT touch git,
do NOT connect to any server/database). Work only inside your output path in the scratchpad
`<work>/out/`.

## Tools you can use

- `yt-dlp "ytsearch15:<query>" --flat-playlist -J` — YouTube search without an API key (title, channel, id, duration).
  Try several queries per meme (Korean title, aliases, the person + phrase, the song + "챌린지", "공식", the channel name).
- `yt-dlp -j --skip-download "https://www.youtube.com/watch?v=<id>"` — full details of ONE candidate:
  `channel`, `channel_id`, `channel_is_verified`, `channel_follower_count`, `upload_date`, `title`, `description`,
  and `formats[].height` (need a format with height >= 720; for vertical Shorts use the short side: width >= 720).
- `curl -s -o /dev/null -w '%{http_code}' https://i.ytimg.com/vi/<id>/maxresdefault.jpg` → must be 200.
- `curl -s "https://www.youtube.com/oembed?url=https://www.youtube.com/watch?v=<id>&format=json"` → must be 200 (embeddable);
  its `author_name` is the channel name you must write in `channel_name` EXACTLY.
- WebSearch / WebFetch (or `curl -sL -A 'Mozilla/5.0 (Macintosh) AppleWebKit/537.36 Chrome/131 Safari/537.36' <url>`) to read news
  articles and confirm who made the original scene and which channel is official.
- Validate your candidates file at the end:
  `cd <repo> && node scripts/check-preview-candidates.mjs <your-candidates.json>` (no key, writes nothing).
  The last line must show failed: 0. Fix or drop failing candidates and re-run.

Be efficient: don't run more than ~6 yt-dlp searches per meme. Run independent shell commands in parallel where possible.

## Video rules (which channel counts as "official/original")

ALLOWED uploader = the rights holder of the scene:
- The original creator's OWN channel: the streamer / YouTuber / TikToker / comedian who made the scene
  (their main channel, or their official clip/replay channel — only if the creator links it or it is clearly run by them,
  e.g. same branding, linked from the main channel, verified). Their own YouTube Shorts are fine.
- Artist / agency / label official channels (HYBE LABELS, SMTOWN, JYP, 1theK, STUDIO CHOOM, the artist's own channel, M2, etc.).
  For a K-pop dance challenge: the artist's official challenge video/Shorts, the official MV, or an official performance clip.
- Broadcaster / production / OTT official channels (KBS/MBC/SBS/JTBC/tvN/Mnet/ENA/Netflix Korea/TVING/Coupang Play and their
  official clip channels like "SBS Catch", "MBCentertainment", "KBS Entertain", "tvN D ENT", "디글", "샾잉", "14F", etc.).
- Brand official channel for ad-born memes; official league/club channels for sports moments.
- Phenomenon memes with no single origin scene (food/fashion/lifestyle craze): an official broadcaster or newspaper
  news report video showing the phenomenon is allowed → use `source_role: "usage_example"`.

NOT ALLOWED: reuploads by others, "모음/정리/레전드" channels not owned by the rights holder, reaction videos,
fan-made edits/fancams by non-official accounts, AI/remake videos, lyric videos by third parties, SD-only uploads,
videos where the meme scene doesn't appear.

Prefer: the actual origin scene > the creator's own re-cut of it > an official performance > an official news report.
Prefer landscape watch videos when equal (they have maxresdefault more reliably).

## Candidate file format (for video lanes) — `check-preview-candidates.mjs` contract

```json
{
  "checked_at": "2026-12-02T00:00:00.000Z",
  "slice": "<your lane id>",
  "results": [
    { "meme_slug": "<slug from your input>", "short_id": "<short_id>", "decision": "found",
      "candidates": [ {
        "url": "https://www.youtube.com/watch?v=<id>",
        "platform": "youtube",
        "external_id": "<id>",
        "title": "<video title>",
        "channel_name": "<oEmbed author_name, exact>",
        "source_role": "original",
        "rights_basis": "official_embed",
        "why": "<Korean, one line: what the video shows and why this channel is the rights holder>"
      } ] },
    { "meme_slug": "<slug>", "short_id": "<short_id>", "decision": "none", "note": "<Korean: why nothing qualifies>" }
  ]
}
```

- `platform` is "youtube" for watch URLs, "youtube_shorts" for https://www.youtube.com/shorts/<id> URLs.
- `source_role`: original | official_reupload | earliest_known | usage_example.
- One candidate per meme (the best one). Every input meme must appear exactly once in `results`.
- Do NOT reuse any video whose `audit_excluded` is set in your input (it was already rejected).
- `checked_at` must not be in the future (use 2026-12-02T00:00:00.000Z).

## Text quality gate (for writing lanes) — this is how the site decides "publishable"

- prose = description + origin + usage_note (counted only if >= 40 chars) + caution (only if >= 40) + usage example texts. Need >= 250.
- score >= 5, where: description >= 400 chars → 3 (>=250 → 2, >=150 → 1); origin >= 60 → 2 (>=30 → 1); +1 per usage example (max 2);
  +1 per distinct source (max 2); +1 video; +1 usage_note >= 40; +1 caution >= 40; +1 if >= 3 tags.
  Aim for: description 400–700 chars, origin 60–200 chars, usage_note and caution 40+ chars each, 2 usage examples.
- Sources: >= 2 distinct public URLs that are independent documents, at least one NOT namu.wiki / wikipedia. News articles,
  official posts, broadcaster pages, the creator's own post. Every fact in the text must be supported by a source you opened.
- Style (match the existing site): Korean, plain declarative "~다" sentences, concrete facts (who, when, which program/stream/song,
  what was said or done, how it spread, how people use it now). No hype, no filler like "큰 화제를 모으며 인터넷 밈으로 자리 잡았다",
  no repeated template sentences, no emoji. Don't mention MemeCatch. `usage_examples` = [{"situation": "...", "text": "..."}] — natural
  chat lines a Korean user would actually send.
- caution: real caveats (misattribution, offensive readings, it's a person's name, don't use at work, etc.). Not generic.
- safety: anything sexual, hateful, targeting a private person, or mocking a disaster/crime victim → skip the meme.
