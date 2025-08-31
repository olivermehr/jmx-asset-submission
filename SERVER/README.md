# jmx_asset_checker

This project exposes a simple HTTP API that checks whether a crypto asset meets
certain liquidity and social criteria.  It uses the 0x API, CoinGecko, and the
Twitter API to evaluate an asset.

The application is written in Rust with [axum](https://crates.io/crates/axum)
and loads configuration from environment variables (via `.env`).  A running
server listens on `127.0.0.1:8080`.

## Building and Running

```bash
# build the binary
cargo build

# run the server
cargo run
```

Create a `.env` file in the project root containing the required API keys and
RPC URLs.  The environment variables referenced in the code are:

```
TWITTER_KEY=your-twitter-bearer-token
CG_KEY=your-coingecko-api-key
ZEROEX_KEY=your-0x-api-key
BASE_RPC=...
ETHEREUM_RPC=...
BINANCE_RPC=...
AVALANCHE_RPC=...
OPTIMISM_RPC=...
ARBITRUM_RPC=...
DATABASE_URL=postgres://user:password@localhost/db
ADMIN_KEY=some-secret
```

## API

Three routes are exposed:

- `GET /` – health check that returns `"Server Ready"`.
- `GET /token-check` – checks an asset using several data sources.
- `GET /assets` – list all stored asset requests.
- `DELETE /asset` – remove a request by CoinGecko id (requires `X-Admin-Key`).

The `/token-check` endpoint expects the following **query parameters** (camel
case):

- `assetId` – the CoinGecko asset id
- `tokenAddress` – ERC‑20 token address
- `chainId` – EVM chain id (corresponding RPC URLs must be provided in `.env`)
- `twitter` – Twitter username

Example request:

```bash
curl \
  'http://localhost:8080/token-check?tokenAddress=0xAC1Bd2486aAf3B5C0fc3Fd868558b082a531B2B4&chainId=8453&assetId=toshi&twitter=Toshi_base'
```

A successful check returns JSON `{ "response": true }`.  On failure an error
message is returned with an appropriate HTTP status.  The error messages are
defined in [`src/error.rs`](src/error.rs).

## Testing

Integration tests reside under [`tests/`](tests).  They assume the server is
already running on `localhost:8080`.  Start the server first and then run:

```bash
cargo test
```

The test suite sends requests to the running server and validates the responses.
The final test (`cg_test`) is ignored by default.

