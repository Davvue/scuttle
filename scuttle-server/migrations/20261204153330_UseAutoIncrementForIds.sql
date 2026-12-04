-- Add migration script here
DROP TABLE IF EXISTS links;

CREATE TABLE IF NOT EXISTS links (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    slug TEXT NOT NULL,
    destination TEXT NOT NULL
);