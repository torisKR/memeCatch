-- MemeCatch Plus paid through Groble (정기결제). The server writes both tables
-- as service_role, and only from a webhook whose signature it has verified
-- (server/src/routes/plus.rs). No other role reads or writes them.
--
-- The retired billing_* and plus_* tables are records of the product that
-- ended on 2026-11-15 and are not used here.

create table public.groble_subscriptions (
  -- The `?ref=` value the checkout sent, which Groble repeats on every event
  -- of the subscription it started.
  seller_reference text primary key
    check (seller_reference ~ '^[A-Za-z0-9._:=~-]{1,128}$'),
  user_id uuid not null references public.profiles(id) on delete cascade,
  status text not null
    check (status in ('active', 'past_due', 'cancel_requested', 'terminated')),
  current_round integer check (current_round is null or current_round > 0),
  next_billing_date date,
  -- Plus ends here even if Groble's "terminated" event never arrives.
  access_until timestamptz not null,
  last_merchant_uid text,
  last_event_at timestamptz not null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index groble_subscriptions_user_idx
  on public.groble_subscriptions (user_id, access_until desc);

create table public.groble_webhook_events (
  idempotency_key text primary key check (btrim(idempotency_key) <> ''),
  event_id text,
  event_type text not null,
  occurred_at timestamptz not null,
  merchant_uid text,
  seller_reference text,
  user_id uuid references public.profiles(id) on delete set null,
  -- What the event said about the order. The buyer's name, email address,
  -- phone number and answers are left out before it is stored.
  payload jsonb not null check (octet_length(payload::text) <= 16384),
  received_at timestamptz not null default now()
);

-- The event's own id is inside the signature; the idempotency key is not.
create index groble_webhook_events_event_id_idx
  on public.groble_webhook_events (event_id);

create index groble_webhook_events_reference_idx
  on public.groble_webhook_events (seller_reference, occurred_at desc);

alter table public.groble_subscriptions enable row level security;
alter table public.groble_webhook_events enable row level security;
revoke all on table public.groble_subscriptions from public, anon, authenticated;
revoke all on table public.groble_webhook_events from public, anon, authenticated;
grant select, insert, update on table public.groble_subscriptions to service_role;
grant select, insert on table public.groble_webhook_events to service_role;
