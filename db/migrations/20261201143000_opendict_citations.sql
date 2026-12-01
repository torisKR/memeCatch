begin;

-- One selected sense per pilot meme, separate from editorial prose and sources.
create table public.meme_opendict_citations (
  meme_id uuid primary key references public.memes(id) on delete cascade,
  search_term text not null check (btrim(search_term) <> ''),
  headword text not null check (btrim(headword) <> ''),
  target_code bigint not null check (target_code > 0),
  sense_no smallint not null check (sense_no between 0 and 999),
  definition text not null check (btrim(definition) <> ''),
  part_of_speech text,
  original_word text,
  dictionary_url text not null check (
    dictionary_url = 'https://opendict.korean.go.kr/dictionary/view?sense_no=' || target_code::text
  ),
  category text not null check (btrim(category) <> ''),
  fetched_at timestamptz not null,
  license text not null check (license = 'CC BY-SA 2.0 KR')
);

alter table public.meme_opendict_citations enable row level security;
revoke all on public.meme_opendict_citations from public, anon, authenticated;
grant select on public.meme_opendict_citations to anon, authenticated;
grant select, insert, update, delete on public.meme_opendict_citations to service_role;

create policy "Dictionary citations for approved memes are public"
  on public.meme_opendict_citations for select to anon, authenticated
  using (exists (
    select 1 from public.memes m
    where m.id = meme_opendict_citations.meme_id and m.moderation_status = 'approved'
  ));

commit;
