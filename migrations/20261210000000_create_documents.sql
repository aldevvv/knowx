CREATE TABLE knowledge_documents (
    id uuid PRIMARY KEY,
    title text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 200),
    content text NOT NULL CHECK (octet_length(content) BETWEEN 1 AND 1048576),
    agent_id text NOT NULL CHECK (agent_id ~ '^[a-z][a-z0-9_-]{0,63}$'),
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX knowledge_documents_created_at_id_idx
    ON knowledge_documents (created_at DESC, id DESC);
