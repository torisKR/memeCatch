-- Apply before serving /works or applying the separately reviewed catalog seed.
create table public.kmdb_works (
    kmdb_id text primary key check (kmdb_id ~ '^[A-Z][0-9]{5}$'),
    slug text not null unique check (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    title text not null check (btrim(title) <> ''),
    original_title text,
    english_title text,
    production_year smallint not null check (production_year between 1888 and 2100),
    directors text[] not null default '{}',
    principal_cast text[] not null default '{}' check (cardinality(principal_cast) <= 5),
    production_companies text[] not null default '{}',
    kmdb_url text not null check (
        kmdb_url = 'https://www.kmdb.or.kr/db/kor/detail/movie/' ||
                   left(kmdb_id, 1) || '/' || substr(kmdb_id, 2)
    ),
    source_url text not null,
    source_label text not null,
    source_license text not null,
    imported_on date not null
);

create table public.meme_works (
    meme_id uuid not null references public.memes(id) on delete cascade,
    work_id text not null references public.kmdb_works(kmdb_id) on delete cascade,
    relation text not null check (relation = 'origin'),
    confidence text not null check (confidence in ('high', 'medium', 'low')),
    verified_at timestamptz,
    check (confidence <> 'high' or verified_at is not null),
    primary key (meme_id, work_id)
);

create index meme_works_work_id_idx on public.meme_works (work_id);

alter table public.kmdb_works enable row level security;
alter table public.meme_works enable row level security;
revoke all on public.kmdb_works, public.meme_works from public, anon, authenticated;
grant select on public.kmdb_works, public.meme_works to anon, authenticated;

-- Filter candidate links before the application checks the reviewed media ledger.
-- Live embeds from Instagram /p/ require the catalog's manual video check.
create policy meme_works_public_read on public.meme_works
    for select to anon, authenticated using (
        confidence = 'high' and verified_at is not null
        and exists (
            select 1 from public.memes m
            where m.id = meme_works.meme_id
              and m.moderation_status in ('approved', 'limited')
              and m.published_at is not null
              and m.origin_kind <> 'house_original'
        )
        and exists (
            select 1 from public.meme_contents c
            where c.meme_id = meme_works.meme_id
              and c.moderation_status = 'approved'
              and c.availability = 'live'
              and c.type in ('video', 'embed')
              and nullif(btrim(c.url), '') is not null
              and not (
                  c.url ~* '^https?://(www[.])?instagram[.]com/p/'
                  and c.manual_video_verified is not true
              )
        )
    );

create policy kmdb_works_public_read on public.kmdb_works
    for select to anon, authenticated using (
        exists (select 1 from public.meme_works mw where mw.work_id = kmdb_works.kmdb_id)
    );
