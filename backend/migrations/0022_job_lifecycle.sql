-- Gaps in the job lifecycle (docs/qa/vacios-mvp.md, MVP-09, MVP-11, MVP-12
-- and MVP-14).

-- MVP-09: a technician who cannot go has a way to say so. Each withdrawal
-- is kept: it is what a technician's record shows, it stops them bidding
-- again on an auction they walked away from, and it is the count MVP-14
-- asks reputation to reflect.
CREATE TABLE IF NOT EXISTS job_withdrawals (
    id BIGSERIAL PRIMARY KEY,
    job_request_id UUID NOT NULL REFERENCES job_requests(id) ON DELETE CASCADE,
    technician_profile_id INT NOT NULL REFERENCES technician_profiles(id) ON DELETE CASCADE,
    reason TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (job_request_id, technician_profile_id)
);

CREATE INDEX IF NOT EXISTS job_withdrawals_technician_idx ON job_withdrawals (technician_profile_id);

-- An auction a technician withdrew from goes back to the client, who can
-- pick another offer. The next winner must then pay their own credit, and
-- a later refund must go to whoever is on the job, not to whoever left.
-- With one `job_won` (and one `refund`) allowed per *job*, the second
-- winner's charge was swallowed by `ON CONFLICT DO NOTHING` and a refund
-- would have paid back the technician who walked away. Both become one
-- per job *and technician*.
DROP INDEX IF EXISTS credit_ledger_one_win_per_job;
CREATE UNIQUE INDEX IF NOT EXISTS credit_ledger_one_win_per_job_and_technician
    ON credit_ledger (job_request_id, technician_profile_id) WHERE reason = 'job_won';

DROP INDEX IF EXISTS credit_ledger_one_refund_per_job;
CREATE UNIQUE INDEX IF NOT EXISTS credit_ledger_one_refund_per_job_and_technician
    ON credit_ledger (job_request_id, technician_profile_id) WHERE reason = 'refund';

-- MVP-12: a direct hire now carries a price and an arrival estimate, given
-- by the technician when accepting, the same pair an offer carries. The
-- estimate of the chosen offer is kept too, so both kinds read the same.
ALTER TABLE job_requests
    ADD COLUMN IF NOT EXISTS agreed_eta TEXT;

-- MVP-11: when the job last moved, so an active job nobody advances can be
-- noticed. Starts at now() for existing rows: a job that has been sitting
-- since before this migration gets the full window from the deploy rather
-- than expiring on the spot.
ALTER TABLE job_requests
    ADD COLUMN IF NOT EXISTS last_activity_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- The technician has been reminded that the job is going stale. Reset
    -- whenever the job moves, so each quiet stretch gets one reminder.
    ADD COLUMN IF NOT EXISTS stale_warned_at TIMESTAMPTZ;

-- The sweeper's lookups: open work by age.
CREATE INDEX IF NOT EXISTS job_requests_open_by_age_idx
    ON job_requests (status, job_kind, created_at)
    WHERE status IN ('pending', 'active');
