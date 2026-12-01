SET default_transaction_read_only = on;

-- Run with psql -X -qAt -v ON_ERROR_STOP=1. Each result is one JSON line.
-- Only public text is projected. Source URLs are reduced to counts and platform
-- video identities to comparison keys. Author and session identifiers stay in DB.
SELECT jsonb_build_object('kind', 'snapshot', 'read_only', current_setting('transaction_read_only'),
    'captured_at', statement_timestamp(), 'timezone', current_setting('TimeZone'));

WITH live_meme AS (
    SELECT * FROM public.memes WHERE moderation_status IN ('approved', 'limited')
), source_counts AS (
    SELECT s.meme_id,
        count(DISTINCT NULLIF(lower(btrim(s.source_url,
            U&'\0009\000A\000B\000C\000D\0020\00A0\1680\2000\2001\2002\2003\2004\2005\2006\2007\2008\2009\200A\2028\2029\202F\205F\3000\FEFF')), ''))
            FILTER (WHERE s.hidden_from_public IS NOT TRUE) AS public_source_count,
        count(*) FILTER (WHERE s.hidden_from_public IS NOT TRUE
            AND s.copyright_status::text IN ('unknown', 'unverified', 'restricted')) AS source_rights_review_candidates
    FROM public.meme_sources s JOIN live_meme m ON m.id = s.meme_id
    GROUP BY s.meme_id
), tagged AS (
    SELECT t.meme_id, count(*) AS tag_count FROM public.meme_tags_map t
    JOIN live_meme m ON m.id = t.meme_id GROUP BY t.meme_id
), media AS (
    SELECT c.meme_id,
        bool_or(c.availability::text NOT IN ('dead', 'region_blocked') OR c.availability IS NULL) AS has_depth_media,
        count(*) FILTER (WHERE c.availability = 'live' AND c.type IN ('video', 'embed')) AS live_video_rows,
        count(*) FILTER (WHERE c.availability = 'live' AND c.type = 'embed' AND lower(c.platform) = 'instagram'
            AND c.url ~ '/p/' AND NOT c.manual_video_verified) AS unverified_instagram_post_rows,
        count(*) FILTER (WHERE c.availability::text NOT IN ('dead', 'region_blocked')
            AND coalesce(c.thumbnail_url, '') ~ '^(https://catchmeme[.]com)?/api/media/meme-card-art/') AS card_art_rows,
        count(*) FILTER (WHERE c.availability::text NOT IN ('dead', 'region_blocked') AND c.is_representative
            AND coalesce(c.thumbnail_url, '') ~ '^(https://catchmeme[.]com)?/api/media/meme-card-art/') AS representative_card_art_rows,
        count(*) FILTER (WHERE c.availability::text NOT IN ('dead', 'region_blocked') AND c.is_representative) AS representative_rows,
        array_agg(DISTINCT md5(regexp_replace(lower(c.platform), ' shorts$', '') || ':' || c.content_id))
            FILTER (WHERE c.type IN ('video', 'embed') AND c.availability = 'live'
                AND nullif(btrim(c.content_id), '') IS NOT NULL AND c.platform IS NOT NULL) AS live_video_keys
    FROM public.meme_contents c JOIN live_meme m ON m.id = c.meme_id
    WHERE c.moderation_status = 'approved' GROUP BY c.meme_id
)
SELECT jsonb_build_object('kind', 'meme', 'id', m.id, 'short_id', m.short_id, 'slug', m.slug,
    'title', m.title, 'aliases', m.aliases, 'summary', m.summary, 'status', m.moderation_status,
    'origin_kind', m.origin_kind, 'category', m.category, 'doc_class', m.doc_class,
    'description', m.description, 'origin', m.origin, 'usage_note', m.usage_note,
    'caution', m.caution, 'usage_examples', m.usage_examples, 'trend_score', m.trend_score,
    'updated_at', m.updated_at, 'published_at', m.published_at, 'content_reviewed', m.content_reviewed_at IS NOT NULL,
    'year_precision', m.year_precision, 'safety_level', m.safety_level, 'lifecycle_status', m.lifecycle_status,
    'tag_count', coalesce(t.tag_count, 0), 'source_count', coalesce(s.public_source_count, 0),
    'source_rights_review_candidates', coalesce(s.source_rights_review_candidates, 0),
    'has_depth_media', coalesce(c.has_depth_media, false), 'live_video_rows', coalesce(c.live_video_rows, 0),
    'unverified_instagram_post_rows', coalesce(c.unverified_instagram_post_rows, 0),
    'card_art_rows', coalesce(c.card_art_rows, 0), 'representative_card_art_rows', coalesce(c.representative_card_art_rows, 0),
    'representative_rows', coalesce(c.representative_rows, 0), 'live_video_keys', coalesce(c.live_video_keys, ARRAY[]::text[]))
FROM live_meme m LEFT JOIN source_counts s ON s.meme_id = m.id
LEFT JOIN tagged t ON t.meme_id = m.id LEFT JOIN media c ON c.meme_id = m.id ORDER BY m.id;

-- Current, reviewed translations exposed by the anon RLS policy. The route
-- also requires all four text fields, a supported locale and base depth.
SELECT jsonb_build_object('kind', 'translation', 'id', t.meme_id, 'locale', t.locale,
    'slug', t.localized_slug, 'title', t.title, 'summary', t.summary, 'aliases', t.aliases,
    'description', t.description, 'origin', t.origin, 'usage_note', t.usage_note,
    'caution', t.caution, 'usage_examples', t.usage_examples, 'updated_at', t.updated_at)
FROM public.meme_translations t JOIN public.memes m ON m.id = t.meme_id
WHERE m.moderation_status IN ('approved', 'limited') AND t.status = 'reviewed'
    AND t.reviewed_at IS NOT NULL AND t.reviewed_by IS NOT NULL AND m.updated_at = t.source_updated_at
    AND t.locale IN ('en', 'ja', 'zh', 'zh-tw') ORDER BY t.meme_id, t.locale;

SELECT jsonb_build_object('kind', 'translation_coverage', 'locale', t.locale, 'status', t.status,
    'count', count(*), 'current_reviewed_count', count(*) FILTER (WHERE t.status = 'reviewed'
        AND t.reviewed_at IS NOT NULL AND t.reviewed_by IS NOT NULL AND m.updated_at = t.source_updated_at))
FROM public.meme_translations t JOIN public.memes m ON m.id = t.meme_id
WHERE m.moderation_status IN ('approved', 'limited') GROUP BY t.locale, t.status ORDER BY t.locale, t.status;

-- Anonymous frequency distribution, plus the same displayed operator label the
-- public page uses. No nickname or account ID is returned.
WITH by_author AS (
    SELECT p.user_id, coalesce(pr.nickname = '운영자', false) AS operator_label,
        count(*) AS posts, count(*) FILTER (WHERE coalesce(p.like_count, 0) = 0
            AND coalesce(p.comment_count, 0) = 0) AS zero_interactions,
        sum(coalesce(p.like_count, 0)) AS likes, sum(coalesce(p.comment_count, 0)) AS comments
    FROM public.community_posts p LEFT JOIN public.profiles pr ON pr.id = p.user_id
    WHERE p.status = 'visible' GROUP BY p.user_id, pr.nickname
)
SELECT jsonb_build_object('kind', 'community_author_frequency', 'displayed_operator_label', operator_label,
    'posts_per_author', posts, 'authors', count(*), 'zero_interaction_posts', sum(zero_interactions),
    'likes', sum(likes), 'comments', sum(comments))
FROM by_author GROUP BY operator_label, posts ORDER BY posts DESC, operator_label DESC;

-- Local events are a coarse indicator, independent of GA4 and Search Console.
SELECT jsonb_build_object('kind', 'view_events', 'window_hours', w.hours, 'events', count(v.id),
    'distinct_session_hashes', count(DISTINCT v.session_hash), 'distinct_memes', count(DISTINCT v.meme_id))
FROM (VALUES (24), (72), (168)) AS w(hours)
LEFT JOIN public.view_events v ON v.created_at >= statement_timestamp() - make_interval(hours => w.hours)
    AND v.created_at <= statement_timestamp()
GROUP BY w.hours ORDER BY w.hours;

SELECT jsonb_build_object('kind', 'news_vote_signal', 'age_group', v.age_group,
    'stat_rows', count(*), 'memes', count(DISTINCT v.meme_id), 'votes', coalesce(sum(v.cnt), 0))
FROM public.generation_vote_stats v
WHERE v.age_group IN ('20s', '30s', '40s') AND v.vote IN ('know', 'use')
GROUP BY v.age_group ORDER BY v.age_group;

-- Preflight SELECTs used to verify the read-only session, deployed schemas and
-- anonymous visibility. Kept commented so the data export stays JSONL.
/*
SELECT current_setting('transaction_read_only'), current_timestamp, current_setting('TimeZone');

SELECT table_name, string_agg(column_name || ':' || data_type, ', ' ORDER BY ordinal_position)
FROM information_schema.columns
WHERE table_schema = 'public' AND (table_name IN ('memes','meme_contents','meme_sources','meme_tags_map')
    OR table_name ~ 'view|rank|weekly|news|community|translation|brief')
GROUP BY table_name ORDER BY table_name;

SELECT schemaname, tablename, policyname, roles, cmd, qual FROM pg_policies
WHERE schemaname = 'public' AND tablename IN
    ('memes','meme_contents','meme_sources','meme_tags_map','meme_translations','community_posts','view_events')
ORDER BY tablename, policyname;

SELECT table_name FROM information_schema.tables
WHERE table_schema = 'public' AND table_name ~ 'view|vote|rank|profile' ORDER BY table_name;

SELECT type::text, platform, moderation_status::text, availability::text, count(*)
FROM public.meme_contents GROUP BY 1,2,3,4 ORDER BY 1,2,3,4;
*/
