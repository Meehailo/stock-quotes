# stock-quotes

Workspace with three crates:
- `common` — shared protocol, models, codec
- `quote_server` — TCP command server + UDP quote streaming
- `quote_client` — TCP command sender + UDP listener + keep-alive ping

## Run the server

```bash
cargo run -p quote_server
```

Custom server config:

```bash
cargo run -p quote_server --   --tcp-host 127.0.0.1   --tcp-port 7878   --quote-interval-ms 500   --heartbeat-timeout-s 5   --tickers-file resources/tickers.txt
```

## Run the client

```bash
cargo run -p quote_client
```

Custom client config:

```bash
cargo run -p quote_client --   --server-host 127.0.0.1   --server-port 7878   --udp-host 127.0.0.1   --udp-port 4001   --tickers AAPL,TSLA   --ping-interval-s 1
```

## Run tests

```bash
cargo test
```

Or per crate:

```bash
cargo test -p common
cargo test -p quote_server
cargo test -p quote_client
```
