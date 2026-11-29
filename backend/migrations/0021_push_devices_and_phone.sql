-- Push notifications and the technician's phone
-- (docs/qa/vacios-mvp.md, MVP-01 and decision 11).
--
-- Until now nobody learned that anything had happened unless they had the
-- right screen open: a technician did not hear of a direct request, a
-- winning bidder did not know they had won (and had already been charged
-- a credit), a client did not know offers had arrived.

-- One row per installed app that can receive pushes. A token identifies a
-- device installation, not a person, so it is unique on its own: when a
-- second account signs in on the same phone the row moves to that account
-- instead of the previous one going on receiving their notifications.
CREATE TABLE IF NOT EXISTS device_tokens (
    id BIGSERIAL PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token TEXT NOT NULL UNIQUE,
    platform TEXT NOT NULL CHECK (platform IN ('android', 'ios')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS device_tokens_user_idx ON device_tokens (user_id, updated_at DESC);

-- The technician's mobile, stored as +51 followed by nine digits. Asked for
-- in the profile, never listed in `/providers`, and shown only to the
-- client of a job the technician is actively working on: it is what
-- support, WhatsApp and Yape run on. Nullable for profiles saved before
-- this migration; saving the profile again requires it.
ALTER TABLE technician_profiles
    ADD COLUMN IF NOT EXISTS phone TEXT;
