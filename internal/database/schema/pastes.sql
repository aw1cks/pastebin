CREATE TABLE pastes (
    pk SERIAL PRIMARY KEY,
    id UUID DEFAULT gen_random_uuid(),

    -- Metadata
    title VARCHAR(255) NOT NULL,
    mime_type VARCHAR(255) NOT NULL,
    source_ip INET NOT NULL,
    request_id UUID NOT NULL,

    -- Paste Content
    content TEXT NOT NULL
);

CREATE INDEX idx_pastes_id ON pastes(id);
CREATE INDEX idx_pastes_source_ip ON pastes(source_ip);
