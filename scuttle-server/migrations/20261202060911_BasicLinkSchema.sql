-- Add migration script here
CREATE TABLE links (
    id TEXT PRIMARY KEY NOT NULL,
    slug TEXT NOT NULL,
    destination TEXT NOT NULL
)