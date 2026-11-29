-- Category and district on jobs, technicians and addresses
-- (docs/qa/vacios-mvp.md, MVP-02 and MVP-03).
--
-- "Cerca" had no notion of where anyone was: the distance shown was a
-- fixed string, the map pins were invented, and every technician saw every
-- open auction in the country, of every trade, and could spend credits on
-- them. For the MVP the zone is the district (decision 8 of that
-- document): a job happens in one district, a technician covers a list of
-- them, and matching is equality. The canonical slugs live in
-- `src/shared/catalog.rs`.

-- Which districts a technician works in. Empty until they save their
-- profile again, and an empty list matches no job: a technician who has
-- not said where they work does not get work from anywhere.
ALTER TABLE technician_profiles
    ADD COLUMN IF NOT EXISTS districts TEXT[] NOT NULL DEFAULT '{}';

-- The district of a saved address, so a new request can start from it.
-- Nullable: addresses saved before this migration have none, and the app
-- asks for it when one of those is used.
ALTER TABLE client_addresses
    ADD COLUMN IF NOT EXISTS district TEXT;

-- What the job is and where. Until now the trade only travelled inside
-- `title` ("Gasfitería: …"), which nothing could filter on.
--
-- Nullable because every job created before this has neither. The API
-- requires both on every new direct or bidding job; a NULL here only
-- means "from before districts existed", and the bidding feed treats it
-- as unrestricted. Those auctions expire within 14 days anyway.
ALTER TABLE job_requests
    ADD COLUMN IF NOT EXISTS category TEXT,
    ADD COLUMN IF NOT EXISTS district TEXT;

-- The feed's lookup: open auctions in a set of trades and districts.
CREATE INDEX IF NOT EXISTS job_requests_open_bidding_area_idx
    ON job_requests (category, district, created_at DESC)
    WHERE job_kind = 'bidding' AND status = 'pending';

-- `distance`, `pin_top` and `pin_left` were placeholders ("0.5 km", a pin
-- at 45%/35% of a picture) that the app showed as if they were real. The
-- API no longer reads or returns them. The columns stay until a later
-- cleanup migration, so they get defaults: new rows stop having to invent
-- a value.
ALTER TABLE technician_profiles
    ALTER COLUMN pin_top SET DEFAULT 0,
    ALTER COLUMN pin_left SET DEFAULT 0;
