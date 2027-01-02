-- Keep the existing reserve_meme_export() callable for an old server during
-- a rolling deploy. Both versions use the same lock and attempt ledger.
-- Apply this migration before the new server, via the existing operator gate.
-- To roll back the *new* function after reverting the server:
--   drop function if exists public.reserve_meme_export_for_quality(boolean);
-- No existing table, row, legacy function, or billing rule is changed.

begin;
create or replace function public.reserve_meme_export_for_quality(p_hd boolean)
returns text
language plpgsql
security definer
set search_path = pg_catalog
as $function$
declare
  v_uid uuid := auth.uid();
  v_now timestamptz;
  v_entitlement text := 'free';
  v_limit integer;
begin
  if v_uid is null then
    raise exception using errcode = '42501', message = 'login_required';
  end if;
  if p_hd is null then
    raise exception using errcode = '22023', message = 'invalid_quality';
  end if;
  -- Serialize with the old function as well as simultaneous new requests.
  perform pg_advisory_xact_lock(hashtextextended('meme-export:' || v_uid::text, 0));
  v_now := clock_timestamp();
  -- Same nonterminated access window as the server's Plus membership lookup.
  -- This statement reads the caller's own plan, not a supplied user or plan.
  begin
    if exists (
      select 1 from public.groble_subscriptions
       where user_id = v_uid and status <> 'terminated' and access_until > v_now
    ) then
      v_entitlement := 'plus';
    end if;
  exception when others then
    -- An unavailable membership does not grant paid access. Standard export
    -- retains the existing conservative watermark and Free attempt ceiling.
    v_entitlement := 'unavailable';
  end;
  if p_hd and v_entitlement <> 'plus' then
    if v_entitlement = 'unavailable' then
      raise exception using errcode = 'P0503', message = 'entitlement_unavailable';
    end if;
    raise exception using errcode = 'P0403', message = 'plus_required';
  end if;
  v_limit := case when v_entitlement = 'plus' then 60 else 30 end;
  delete from public.meme_export_requests
   where user_id = v_uid and requested_at < v_now - interval '1 day';
  if (
    select count(*) from public.meme_export_requests
     where user_id = v_uid and requested_at > v_now - interval '1 hour'
  ) >= v_limit then
    raise exception using errcode = 'P0429', message = 'export_quota_exceeded';
  end if;
  insert into public.meme_export_requests (user_id, requested_at) values (v_uid, v_now);
  return v_entitlement;
end;
$function$;
revoke all on function public.reserve_meme_export_for_quality(boolean) from public, anon, authenticated;
grant execute on function public.reserve_meme_export_for_quality(boolean) to authenticated;
commit;
