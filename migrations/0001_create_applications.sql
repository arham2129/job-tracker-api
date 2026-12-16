CREATE TABLE applications (
    id      BIGSERIAL PRIMARY KEY,
    company TEXT NOT NULL,
    role    TEXT NOT NULL,
    status  TEXT NOT NULL DEFAULT 'applied'
            CHECK (status IN ('applied', 'interview', 'offer', 'rejected'))
);
