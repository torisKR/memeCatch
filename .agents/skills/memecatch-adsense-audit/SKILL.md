---
name: memecatch-adsense-audit
description: Audit MemeCatch catalog content and production page readiness before Google AdSense monetization. Use for 광고 수익화, AdSense, or catalog-wide ad suitability review.
---

# MemeCatch AdSense audit

Use [Google Publisher Policies](https://support.google.com/adsense/answer/10502938), [Google Publisher Restrictions](https://support.google.com/adsense/answer/10437795), and [Google's CMP requirements](https://support.google.com/adsense/answer/13554116) as the policy sources. `geo-content` informs editorial quality only; paid-acquisition skills are not publisher policy. Use `aside-browser` for live rendering and the existing `node scripts/audit-adsense-readiness.mjs` for public ads.txt transport.

1. Inventory `public.memes` by moderation status in a read-only transaction. Review all public and limited rows, including items absent from `/explore`. Count nonpublic rows separately and keep them out of ad inventory. Audit translated detail pages, collection/list pages and public user-generated content as separate surfaces before including them in ad inventory.
2. Screen contextual text, internal safety labels, individual media availability and rights records, and editorial quality. Compare `meme_contents`, `meme_media` joined to `media_sources`, and nonhidden `meme_sources`. A reference article, social post, valid video URL, playable embed, usable card image, and commercial-use rights are six different signals. The presence of an approved ledger row is not evidence for unrelated assets on the same page.
3. For final page review, read the published explanation and examples, inspect the actual image and played video/audio (including captions), and match each displayed asset to its own rights evidence. Record confirmed policy issues, publisher restrictions, evidence gaps, and checked-clear pages independently. Keywords, character counts, moderation labels, and a successful HTTP response do not clear or condemn content. Unreviewed or ambiguous pages stay out of the launch set.
4. Compare the public verification meta tag, `/ads.txt`, and the runtime ID gate in `server/src/pages/document.rs` with the intended AdSense account. Confirm account Ready status, Policy Center, crawler authorization, exclusions, and consent in the authorized console. A `data-ads` attribute or loaded script does not establish fill or approval. Check layout with desktop/mobile rendering without clicking ads.
5. Report denominators, completed stages, unresolved item-level reviews, and overlap rules. Keep raw production evidence local; share minimal findings and public references only. Use GPT-6.1 Terra High for independent policy/code and public-surface checks when available.

Do not enable ads, change publisher IDs, hide cards, alter moderation, rehost media, or request Google review during an audit. Ad exclusion and content unpublishing are separate operational changes.
