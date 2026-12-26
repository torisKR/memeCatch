-- 2026-12-26: takes down the one public document whose videos all turned out to be unrelated.
-- Undo: update public.memes set moderation_status = 'approved' where short_id = 'f2u4n8u2';
do $do$
declare n int;
begin
  update public.memes set moderation_status = 'fact_checking' where short_id = 'f2u4n8u2' and moderation_status = 'approved';
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'expected 1 document, got %', n; end if;
end $do$;
