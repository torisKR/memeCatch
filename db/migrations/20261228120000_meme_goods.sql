-- 밈 상품: Coupang Partners products kept per curated meme
-- (data/goods/memes.json). The scheduler's /api/cron/goods-refresh replaces
-- a row after each search; /goods and the meme pages read them.
create table public.meme_goods (
  meme_short_id text primary key,
  keyword text not null,
  landing_url text,
  -- [{id, name, price, image, url, rocket, deal}], cheapest first.
  products jsonb not null default '[]'::jsonb,
  fetched_at timestamptz not null default now()
);

alter table public.meme_goods enable row level security;
revoke all on table public.meme_goods from public, anon, authenticated;
grant select, insert, update, delete on table public.meme_goods to service_role;
