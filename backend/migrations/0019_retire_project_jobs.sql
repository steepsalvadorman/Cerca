-- Project jobs are retired for the MVP (docs/qa/vacios-mvp.md, MVP-04).
--
-- A project job named a `tech_teams` row, and those rows are seed data
-- with no user behind them: the job was born active with no technician,
-- so nobody could advance it, chat on it or finish it, and it held one of
-- the client's open-job slots for good. New ones are refused in
-- `create_job.rs`; this closes the ones already open so their clients are
-- not left waiting on a team that does not exist.

UPDATE job_requests
SET status = 'cancelled',
    cancelled_at = now(),
    cancellation_reason = 'Los proyectos no están disponibles por ahora',
    version = version + 1
WHERE job_kind = 'project' AND status IN ('pending', 'active');
