-- Catalog locator used when a batch or cron job rechecks V inside a write transaction.
select case
  when locator.url is null then locator.stored_id
  when locator.stored_id is null or locator.stored_id = parsed.id then parsed.id
end
from (select nullif(btrim(c.url, E' \t\r\n'), '') as url,
             substring(btrim(c.content_id, E' \t\r\n') from '^[A-Za-z0-9_-]{11}$') as stored_id) locator
cross join lateral (
  select coalesce(
    substring(locator.url from '(?i)^https://(?:[a-z0-9-]+\.)*youtu\.be(?::[0-9]+)?/+([A-Z0-9_-]{11})(?:[/#?]|$)'),
    substring(locator.url from '(?i)^https://(?:[a-z0-9-]+\.)*youtube\.com(?::[0-9]+)?/(?:shorts|embed)/([A-Z0-9_-]{11})(?:[/#?]|$)'),
    substring(locator.url from '(?i)^https://(?:[a-z0-9-]+\.)*youtube\.com(?::[0-9]+)?(?:/[^?#]*)?\?(?:[^&#]*&)*?v=([A-Z0-9_-]{11})(?:[&#]|$)')
  ) as id
) parsed
