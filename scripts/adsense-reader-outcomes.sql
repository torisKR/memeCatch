-- psql -X -v ON_ERROR_STOP=1 -v released_at='2026-12-27T06:00:00+09:00' -f scripts/adsense-reader-outcomes.sql
-- Supply the real first verified production timestamp, including the offset.
-- The release date itself is excluded. Both windows are full Seoul calendar days.
-- Counts are events and 30-day first-party cookie IDs, never people. A returning
-- first touch can be from earlier on the same day. Do not infer retention from it.
-- No raw paths, terms, account identifiers or individual visitor IDs leave the DB.
BEGIN READ ONLY;
SET LOCAL statement_timeout = '15s';
SET LOCAL TIME ZONE 'Asia/Seoul';
WITH release AS (
  SELECT :'released_at'::timestamptz AS published
), windows AS (
  SELECT phase, (published::date + start_day)::timestamptz AS begins,
         (published::date + start_day + 7)::timestamptz AS ends
    FROM release CROSS JOIN (VALUES ('before', -7), ('after', 1)) p(phase, start_day)
), observed AS (
  SELECT *, greatest(0, least(ends::date, current_date) - begins::date) AS complete_days,
         least(ends, current_date::timestamptz) AS through
    FROM windows
), raw AS (
  SELECT w.phase, e.event_name, e.session_id, e.meme_id, e.surface, e.format,
         e.occurred_at::date AS day, e.path LIKE '/memes/%' AS detail,
         e.metadata->>'is_returning' AS returning_marker, e.metadata->>'source' AS channel,
         p.role = 'operator' AS internal
    FROM observed w JOIN public.growth_events e
      ON e.occurred_at >= w.begins AND e.occurred_at < w.through
    LEFT JOIN public.profiles p ON p.id = e.user_id
   WHERE e.source = 'client' AND e.event_name IN ('traffic_source','meme_view','copy')
), external_events AS (
  SELECT r.* FROM raw r
   WHERE r.session_id IS NOT NULL
     AND NOT EXISTS (
       SELECT 1 FROM raw i WHERE i.phase = r.phase AND i.session_id = r.session_id AND i.internal
     )
), visits AS (
  SELECT phase, session_id,
         count(*) FILTER (WHERE event_name = 'traffic_source') AS arrivals,
         count(*) FILTER (WHERE event_name = 'traffic_source' AND detail) AS detail_arrivals,
         count(*) FILTER (WHERE event_name = 'traffic_source' AND returning_marker = 'true') AS returning_arrivals,
         count(*) FILTER (WHERE event_name = 'traffic_source' AND channel = 'naver') AS naver,
         count(*) FILTER (WHERE event_name = 'traffic_source' AND channel = 'google') AS google,
         count(*) FILTER (WHERE event_name = 'traffic_source' AND channel = 'tiktok') AS tiktok,
         count(*) FILTER (WHERE event_name = 'meme_view') AS views,
         count(DISTINCT meme_id) FILTER (WHERE event_name = 'meme_view') AS articles,
         count(DISTINCT day) FILTER (WHERE event_name = 'meme_view') AS view_days,
         count(*) FILTER (WHERE event_name = 'copy' AND surface IN ('reply_picker','reply_article') AND format = 'plain') AS plain,
         count(*) FILTER (WHERE event_name = 'copy' AND surface IN ('reply_picker','reply_article') AND format = 'meme') AS playful
    FROM external_events GROUP BY 1,2
), totals AS (
  SELECT phase, sum(arrivals) AS arrivals, sum(detail_arrivals) AS detail_arrivals,
         sum(naver) AS naver, sum(google) AS google, sum(tiktok) AS tiktok,
         sum(returning_arrivals) AS returning_arrivals,
         sum(views) AS views, count(*) FILTER (WHERE views > 0) AS viewing_ids,
         count(*) FILTER (WHERE articles > 1) AS multi_article_ids,
         count(*) FILTER (WHERE view_days > 1) AS multi_day_viewing_ids,
         sum(plain) AS plain_copies, sum(playful) AS meme_copies
    FROM visits GROUP BY 1
)
SELECT w.phase, w.begins::date AS first_day, (w.ends::date - 1) AS last_day, w.complete_days,
       w.complete_days = 7 AS full_week, t.arrivals, t.detail_arrivals, t.naver, t.google, t.tiktok,
       t.returning_arrivals, t.views, t.viewing_ids, t.multi_article_ids, t.multi_day_viewing_ids,
       -- The new instrument did not exist in the baseline. A missing period is also unknown.
       CASE WHEN w.phase='after' AND t.views>0 THEN t.plain_copies END AS plain_copies,
       CASE WHEN w.phase='after' AND t.views>0 THEN t.meme_copies END AS meme_copies,
       CASE WHEN t.viewing_ids > 0 THEN round(100.0 * t.multi_article_ids / t.viewing_ids, 2) END AS multi_article_pct
  FROM observed w LEFT JOIN totals t USING (phase)
 ORDER BY w.begins;
ROLLBACK;
