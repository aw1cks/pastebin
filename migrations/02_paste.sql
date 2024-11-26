CREATE TABLE IF NOT EXISTS paste (
    pk          SERIAL              PRIMARY KEY,
    paste_id    UUID                NOT NULL DEFAULT gen_random_uuid(),

    -- Metadata
    title       VARCHAR(255)        NOT NULL,
    mime_type   VARCHAR(255)        NOT NULL,
    source_ip   INET                NOT NULL,
    request_id  UUID                NOT NULL,
    -- created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- updated_at TIMETSTAMPTZ,

    -- Paste Content
    content     TEXT                NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_pastes_id          ON paste(paste_id);
CREATE INDEX IF NOT EXISTS idx_pastes_source_ip   ON paste(source_ip);
