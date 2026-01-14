-- Add migration script here
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE IF NOT EXISTS node_rankings (
    -- public keys extract from the endpoint uses compressed public key format
    -- https://learnmeabitcoin.com/technical/keys/public-key/
    public_key VARCHAR(66) PRIMARY KEY NOT NULL,
    alias TEXT NOT NULL,
    -- The scale proposed is sats 100_000_000 for each Bitcoin
    -- Researching showed that the maximum Bitcoin to be distributed is 21 million
    capacity NUMERIC(20, 8) NOT NULL,
    first_seen TIMESTAMPTZ NOT NULL
);
