# shadowpay-relayer-rs

A high-performance, privacy-preserving transaction relayer for [ShadowPay](https://shadowpay.app/) - a privacy-first onchain banking platform.

## Overview

`shadowpay-relayer-rs` is a production-ready Rust implementation of ShadowPay's relayer infrastructure. Relayers are critical for privacy—they submit transactions on behalf of users, pay gas fees, and ensure users never expose their IP addresses or transaction patterns.

## Features

### Core Functionality

- **Transaction Submission Service**
  - Accept encrypted payment authorization proofs from users
  - Validate proof structure (without revealing user identity)
  - Submit transactions to blockchain via RPC
  - Handle gas estimation and fee management
  - Support multiple EVM chains (Ethereum, Polygon, Base, etc.)

- **Privacy Guarantees**
  - No user identity storage or logging
  - Transaction batching to prevent timing analysis
  - IP address anonymization
  - Request queuing with randomized delays
  - No cross-transaction correlation

- **Relayer Economics**
  - Dynamic fee calculation based on gas prices
  - $SPAY token reward tracking
  - Fee abstraction for end users
  - Relayer reputation scoring
  - Performance metrics (success rate, latency)

### Advanced Features

- **Multi-Chain Support**: Unified API across different EVM chains
- **Reliability & Resilience**: Automatic failover, retry logic, health monitoring
- **Monitoring & Observability**: Prometheus metrics, structured logging, dashboards

## Documentation

For more information about ShadowPay, visit:
- **Website**: https://shadowpay.app/
- **Documentation**: https://shadowpay.gitbook.io/spaydocs/
- **Twitter**: https://x.com/shadowpayapp
- **GitHub**: https://github.com/shadowpayapp

## Quick Start

### Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- PostgreSQL 14+ (for transaction state management)
- Access to Ethereum RPC endpoint (Infura, Alchemy, etc.)

### Installation

```bash
# Clone the repository
git clone https://github.com/shadowpayapp/shadowpay-relayer-rs.git
cd shadowpay-relayer-rs

# Build the project
cargo build --release

# Run tests
cargo test
```

### Configuration

Create a `.env` file in the project root:

```env
# Database
DATABASE_URL=postgresql://user:password@localhost/shadowpay_relayer

# Ethereum RPC
ETH_RPC_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY
ETH_CHAIN_ID=1

# Relayer Configuration
RELAYER_PRIVATE_KEY=your_relayer_wallet_private_key
RELAYER_ADDRESS=0x...

# API Server
API_HOST=0.0.0.0
API_PORT=8080

# Logging
RUST_LOG=shadowpay_relayer=info
```

### Running

```bash
# Run the relayer
cargo run --release

# Or use the binary
./target/release/shadowpay-relayer
```

The API will be available at `http://localhost:8080`

## API Endpoints

### POST /api/v1/submit

Submit a payment authorization proof for relaying.

**Request:**
```json
{
  "proof": "base64_encoded_proof",
  "recipient": "0x...",
  "amount": "1000000000000000000",
  "chain_id": 1
}
```

**Response:**
```json
{
  "tx_hash": "0x...",
  "status": "pending",
  "estimated_confirmation": 12
}
```

### GET /api/v1/status/:tx_hash

Get transaction status.

**Response:**
```json
{
  "tx_hash": "0x...",
  "status": "confirmed",
  "block_number": 12345678,
  "confirmations": 12
}
```

### GET /health

Health check endpoint.

## Architecture

```
shadowpay-relayer-rs/
├── src/
│   ├── api/              # HTTP API endpoints
│   ├── relayer/          # Core relayer logic
│   ├── blockchain/       # Chain interaction layer
│   ├── privacy/          # Privacy-preserving utilities
│   ├── metrics/          # Observability
│   └── config/           # Configuration management
├── tests/
│   ├── integration/      # End-to-end tests
│   └── unit/             # Unit tests
├── examples/             # Usage examples
└── docs/                 # API documentation
```

## Development

### Running Tests

```bash
# Unit tests
cargo test

# Integration tests
cargo test --test integration

# With coverage
cargo test --all-features
```

### Building Documentation

```bash
cargo doc --open
```

## Contributing

Contributions are welcome! Please see our [contributing guidelines](CONTRIBUTING.md) for details.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Security

Security issues should be reported privately. Please see [SECURITY.md](SECURITY.md) for details.

## Status

🚧 **Early Development** - This project is in active development. APIs may change.

## Related Projects

- [ShadowPay Documentation](https://shadowpay.gitbook.io/spaydocs/)
- [ShadowPay Web](https://github.com/shadowpayapp/shadowpay-web)

## Support

For questions and support:
- Open an issue on [GitHub](https://github.com/shadowpayapp/shadowpay-relayer-rs/issues)
- Visit our [documentation](https://shadowpay.gitbook.io/spaydocs/)
- Follow us on [Twitter](https://x.com/shadowpayapp)
