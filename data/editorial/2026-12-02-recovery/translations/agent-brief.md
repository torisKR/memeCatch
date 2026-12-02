# MemeCatch translation brief (2026-12-02)

MemeCatch (catchmeme.com) is a Korean meme dictionary. Each Korean meme page is translated into four editions:
`en` (English), `ja` (Japanese), `zh` (Simplified Chinese, mainland), `zh-tw` (Traditional Chinese, Taiwan usage).
Your translations go into an editor review queue (status "machine"); an editor approves them before they go live, so
write them as final, publishable copy.

## Input
A JSON array of memes. Each has the Korean `title, aliases, summary, description, origin, usage_note, caution,
usage_examples` (list of {situation, text}), `existing_slugs` (locale → current localized_slug, may be null) and
`need` (the locales you must produce for that meme — produce ONLY those).

## Rules
- Faithful: translate every sentence of description/origin/usage_note/caution. Do not add facts, opinions or hype; do not drop facts.
  Keep dates, numbers, program/song/channel names exact. Write people's names in the edition's standard form
  (e.g. BLACKPINK Jisoo / ジス / 智秀); if unsure, romanize and keep the Hangul once in parentheses.
- The meme itself: keep the Korean expression readable. `title` = natural edition title + the Korean in parentheses when the
  meme is a Korean phrase, e.g. `Louder / "Raureol" (라우럴)`, `「ジュェジュェイヤ」(줴줴이야)`. In the body, give the Korean once with a
  romanization/pronunciation gloss, then use the edition term.
- usage_examples: translate `situation` naturally; for `text`, keep the Korean meme word (romanized or in Hangul + gloss) inside a
  natural sentence of the edition language so the example still shows how the meme is used.
- summary: one line, <= 120 characters (en) / <= 60 characters (ja, zh, zh-tw).
- aliases: 0–4 strings people of that language would actually search (romanizations, English names); may be empty.
- localized_slug: if `existing_slugs[locale]` is a non-empty string, REUSE IT EXACTLY. Otherwise make one: lowercase, letters/digits
  and single hyphens only, <= 80 chars, ASCII romanization for all four locales (e.g. `jwejwe-iya-gg-meme`), unique within your file.
- Length: each edition's description+origin+usage_note+caution must be at least 250 characters (it will be, if you translate fully).
- Style: plain, neutral dictionary prose. No emoji (unless the Korean example itself is about an emoji), no Markdown.

## Output
Write ONE JSON file (path given in your task):
```json
{"translations": [
  {"short_id": "...", "locale": "en", "localized_slug": "...", "title": "...", "summary": "...", "description": "...",
   "origin": "...", "usage_note": "...", "caution": "...", "aliases": ["..."],
   "usage_examples": [{"situation": "...", "text": "..."}]}
]}
```
One object per (meme, needed locale). `usage_note`/`caution` may be "" only if the Korean is empty.
Validate before finishing: `python3 -c "import json;d=json.load(open('<file>'));print(len(d['translations']))"` and confirm the count
equals the total of all `need` lists in your input. Don't touch any other file; don't connect to any server.
