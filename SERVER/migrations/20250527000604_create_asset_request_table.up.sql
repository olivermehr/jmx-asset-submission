-- Add up migration script here
CREATE TABLE IF NOT EXISTS asset_request (
            id UUID PRIMARY KEY,
            asset_id TEXT UNIQUE NOT NULL,
            token_address TEXT UNIQUE NOT NULL,
            chain_id INTEGER NOT NULL,
            twitter TEXT NOT NULL
            )