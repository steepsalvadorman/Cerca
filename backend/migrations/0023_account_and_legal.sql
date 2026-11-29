-- Store and legal requirements (docs/qa/vacios-mvp.md, MVP-06): delete the
-- account, recover the password, verify the email, accept the terms, and the
-- Libro de Reclamaciones.

ALTER TABLE users
    -- Which version of the terms and privacy policy the person accepted, and
    -- when. Ley 29733 asks for consent to be demonstrable; NULL for accounts
    -- created before this migration, which are asked again in the app.
    ADD COLUMN IF NOT EXISTS terms_version TEXT,
    ADD COLUMN IF NOT EXISTS terms_accepted_at TIMESTAMPTZ,
    -- Set once the person proved they read this inbox: a verification code,
    -- a password reset, or Google vouching for it.
    ADD COLUMN IF NOT EXISTS email_verified_at TIMESTAMPTZ,
    -- Sessions issued before this instant are refused. Moved forward by a
    -- password reset and by deleting the account, which until now could not
    -- end a session: a JWT stayed good for its full seven days whatever
    -- happened to the account (MVP-22).
    ADD COLUMN IF NOT EXISTS sessions_valid_after TIMESTAMPTZ,
    -- The account was deleted and its personal data erased. The row stays so
    -- jobs, reviews and the credit ledger keep pointing at something.
    ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;

-- One-time codes sent by email: password reset and email verification.
-- Only a hash is stored, the code itself travels once, in the email.
CREATE TABLE IF NOT EXISTS account_codes (
    id BIGSERIAL PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    purpose TEXT NOT NULL CHECK (purpose IN ('password_reset', 'email_verification')),
    code_hash TEXT NOT NULL,
    attempts INT NOT NULL DEFAULT 0,
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS account_codes_lookup_idx ON account_codes (user_id, purpose, created_at DESC);

-- Libro de Reclamaciones (Código de Protección y Defensa del Consumidor,
-- art. 150, and its regulation). Every sheet keeps what the consumer wrote,
-- as written: it is a legal record, not a support ticket, so nothing here is
-- ever updated except the provider's answer.
CREATE TABLE IF NOT EXISTS complaints (
    id BIGSERIAL PRIMARY KEY,
    -- Correlative per year, as the sheet is numbered: 2026-000001.
    number TEXT NOT NULL UNIQUE,
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    -- 'reclamo': disagreement with the service. 'queja': with the attention.
    kind TEXT NOT NULL CHECK (kind IN ('reclamo', 'queja')),
    consumer_name TEXT NOT NULL,
    document_type TEXT NOT NULL CHECK (document_type IN ('dni', 'ce', 'pasaporte', 'ruc')),
    document_number TEXT NOT NULL,
    address TEXT NOT NULL,
    phone TEXT,
    email TEXT NOT NULL,
    -- A minor files through a parent or guardian.
    guardian_name TEXT,
    service_description TEXT NOT NULL,
    amount_soles NUMERIC(10, 2),
    detail TEXT NOT NULL,
    request TEXT NOT NULL,
    response TEXT,
    responded_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE SEQUENCE IF NOT EXISTS complaints_number_seq;
