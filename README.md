# Trading Signal Engine

A real-time crypto trading signal engine built with Rust. Connects to Binance WebSocket streams for multiple trading pairs concurrently, computes RSI, MACD, and Bollinger Bands indicators, and emits BUY/SELL/HOLD signals via WebSocket to connected clients. Signals are persisted to PostgreSQL.

---

## Stack

- **Rust + Tokio** — async runtime, one task per trading pair running concurrently
- **tokio-tungstenite** — async WebSocket client for Binance streams
- **axum** — REST API and WebSocket server
- **sqlx + PostgreSQL** — signal persistence with compile-time checked queries
- **reqwest** — fetches historical candles from Binance REST API on startup to seed indicators
- **Rayon** — not used here but the natural next step for CPU-bound indicator parallelism
- **Binance API** — free public API, no key required

---

## Prerequisites

- [Rust](https://rustup.rs/) (stable, 1.83+)
- [Docker Desktop](https://www.docker.com/products/docker-desktop/)
- [sqlx-cli](https://github.com/launchbadge/sqlx) — for running migrations

Install sqlx-cli:

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

---

## Setup

### 1. Clone the repo

```bash
git clone git@github.com:yourusername/trading-signal-engine.git
cd trading-signal-engine
```

### 2. Start PostgreSQL

```bash
docker run --name trading-postgres \
  -e POSTGRES_PASSWORD=password \
  -e POSTGRES_DB=trading \
  -p 5432:5432 \
  -d postgres
```

### 3. Create `.env`

```env
DATABASE_URL=postgres://postgres:password@localhost:5432/trading
BINANCE_WS_URL=wss://stream.binance.com:9443/ws
```

### 4. Run migrations

```bash
sqlx migrate run --database-url postgres://postgres:password@localhost:5432/trading
```

### 5. Start the engine

```bash
cargo run
```

## UI

Open `http://localhost:3000` in your browser after starting the engine.

- Search and select up to 5 markets from the sidebar
- Each market opens in its own tab
- First signal arrives within 60 seconds of subscribing
- Closing a tab unsubscribes from that symbol's stream

---

## How It Works

### Subscribing to a symbol

Connect to the WebSocket endpoint and send a subscribe message:

```bash
wscat -c "ws://localhost:3000/signals/ws"
```

Then send:

```json
{ "action": "Subscribe", "symbol": "BTCUSDT" }
```

You'll start receiving signals within 60 seconds (one per closed 1-minute candle). On first subscription, the engine fetches the last 35 historical candles from Binance REST to seed the indicators — so signals have real values immediately instead of waiting 34 minutes.

### Subscribing to multiple symbols

Send multiple subscribe messages over the same WebSocket connection:

```json
{"action": "Subscribe", "symbol": "BTCUSDT"}
{"action": "Subscribe", "symbol": "ETHUSDT"}
```

Each symbol gets its own stream task and signal engine task running concurrently. All signals flow back through the single WebSocket connection.

### Unsubscribing

```json
{ "action": "Unsubscribe", "symbol": "BTCUSDT" }
```

The stream task for that symbol is cancelled immediately.

---

## Signal Format

```json
{
  "symbol": "BTCUSDT",
  "signal_type": "Hold",
  "price": 80259.81,
  "timestamp": 1777945260000,
  "rsi": 56.78,
  "macd": 5.35,
  "macd_signal": 7.06,
  "bb_upper": 80299.18,
  "bb_lower": 80173.71
}
```

**Signal types:**

- `Buy` — RSI < 30 (oversold) + MACD bullish crossover + price near lower Bollinger Band
- `Sell` — RSI > 70 (overbought) + MACD bearish crossover + price near upper Bollinger Band
- `Hold` — conditions not met, or not enough data yet

---

## API Endpoints

### Signals

| Method | Endpoint                           | Description                         |
| ------ | ---------------------------------- | ----------------------------------- |
| GET    | `/signals`                         | Recent signals from Postgres        |
| GET    | `/signals?symbol=BTCUSDT&limit=10` | Filter by symbol and limit          |
| GET    | `/signals/ws`                      | WebSocket endpoint for live signals |
| GET    | `/health`                          | Health check                        |

### WebSocket Protocol

| Direction       | Message                                          | Description                          |
| --------------- | ------------------------------------------------ | ------------------------------------ |
| Client → Server | `{"action": "Subscribe", "symbol": "BTCUSDT"}`   | Start receiving signals for a symbol |
| Client → Server | `{"action": "Unsubscribe", "symbol": "BTCUSDT"}` | Stop receiving signals for a symbol  |
| Server → Client | Signal JSON                                      | Emitted on every closed candle       |

---

## Indicators

All indicators are implemented from scratch — no external libraries.

| Indicator       | Period  | Purpose                                  |
| --------------- | ------- | ---------------------------------------- |
| RSI             | 14      | Momentum — oversold/overbought detection |
| MACD            | 12/26/9 | Trend direction and momentum crossovers  |
| Bollinger Bands | 20, 2σ  | Price relative to recent range           |

Minimum 34 candles required before MACD produces values. Historical seeding from Binance means this is satisfied on first subscription.

---

## Architecture Notes

- **One tokio task per symbol** — each trading pair runs an independent stream and signal engine concurrently. Adding a new symbol spawns new tasks without affecting existing ones.
- **Broadcast channels** — each symbol has a `tokio::sync::broadcast` channel. Multiple WebSocket clients can subscribe to the same symbol; each gets their own receiver. One engine, many listeners.
- **Per-client cancel map** — each WebSocket client maintains a `HashMap<String, oneshot::Sender<()>>`. Unsubscribing sends on the oneshot, cancelling that symbol's forwarding task cleanly.
- **No MongoDB** — raw ticks are not persisted. Historical candles are fetched from Binance REST on demand and held in memory. Only signals are persisted to Postgres.
- **Historical seeding** — on first subscription, 35 historical 1-minute candles are fetched from `api.binance.com/api/v3/klines` and used to seed the indicator price history, avoiding the 34-minute warmup period.
- **Binance API** — no authentication required for public market data endpoints.
