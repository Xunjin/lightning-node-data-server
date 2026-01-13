-- Add migration script here
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE IF NOT EXISTS node_rankings (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    -- following the public key extract from the endpoint uses compressed public key
    -- https://learnmeabitcoin.com/technical/keys/public-key/ 
    public_key varchar(66) NOT NULL,
    alias VARCHAR(255),
    -- The scale proposed is sats 100_000_000 for each Bitcoin
    -- Researching showed that the maximum Bitcoin to be distributed is 21 million 
    capacity NUMERIC(20, 8) NOT NULL DEFAULT 0,
    first_seen TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX index_identifies_public_key ON node_rankings(public_key);

