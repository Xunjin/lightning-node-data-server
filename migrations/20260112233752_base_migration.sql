-- Add migration script here
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE IF NOT EXISTS node_rankings (
    -- following the public key extract from the endpoint uses compressed public key
    -- https://learnmeabitcoin.com/technical/keys/public-key/
    public_key BYTEA PRIMARY KEY,
    alias VARCHAR(255),
    -- The scale proposed is sats 100_000_000 for each Bitcoin
    -- Researching showed that the maximum Bitcoin to be distributed is 21 million
    capacity NUMERIC(20, 8) NOT NULL,
    first_seen TIMESTAMPTZ
);

CREATE INDEX index_identifies_public_key ON node_rankings(public_key);
