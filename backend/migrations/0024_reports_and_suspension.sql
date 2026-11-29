-- Week 6 of the MVP plan (docs/qa/vacios-mvp.md): reports, suspension and
-- the reconciliation of credit purchases that Culqi left uncertain.

-- MVP-13. A suspended account is refused at login and on every request,
-- whatever token it carries. The row keeps who did it and why, so the
-- decision can be explained and undone.
ALTER TABLE users
    ADD COLUMN IF NOT EXISTS suspended_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS suspension_reason TEXT;

-- "Reportar un problema" from a job or its chat. Filed by one participant
-- about the other; reviewed by a person (cargo run --bin admin -- reports).
CREATE TABLE IF NOT EXISTS reports (
    id BIGSERIAL PRIMARY KEY,
    reporter_id UUID REFERENCES users(id) ON DELETE SET NULL,
    job_request_id UUID REFERENCES job_requests(id) ON DELETE SET NULL,
    target_user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    reason TEXT NOT NULL CHECK (reason IN ('no_show', 'safety', 'harassment', 'fraud', 'quality', 'other')),
    detail TEXT,
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'resolved', 'dismissed')),
    -- What the reviewer decided and did, in their words.
    resolution TEXT,
    resolved_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS reports_open_idx ON reports (created_at) WHERE status = 'open';
CREATE INDEX IF NOT EXISTS reports_target_idx ON reports (target_user_id);

-- One open report per person per job: a second tap adds nothing the first
-- did not say, and a reviewer should not have to read the same one twice.
CREATE UNIQUE INDEX IF NOT EXISTS reports_one_open_per_reporter_and_job
    ON reports (reporter_id, job_request_id) WHERE status = 'open';

-- MVP-16. How the purchase got settled when it was not the charge request
-- itself: 'webhook', 'sweep' or 'manual'. NULL for the normal path.
ALTER TABLE credit_purchases
    ADD COLUMN IF NOT EXISTS reconciled_by TEXT
        CHECK (reconciled_by IS NULL OR reconciled_by IN ('webhook', 'sweep', 'manual'));

CREATE INDEX IF NOT EXISTS credit_purchases_pending_idx
    ON credit_purchases (created_at) WHERE status = 'pending';
