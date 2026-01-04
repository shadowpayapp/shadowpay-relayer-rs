# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project structure
- Core relayer service implementation
- HTTP API with Axum
- Privacy-preserving transaction batching
- Basic blockchain client interface
- Metrics and observability support
- Configuration management
- CI/CD pipeline with GitHub Actions

### Security
- Privacy-first design with no user identity storage
- Transaction batching to prevent timing analysis
- Randomized delays for privacy protection

## [0.1.0] - 2026-01-XX

### Added
- Initial release
- MVP implementation of ShadowPay relayer
- Single-chain support (Ethereum)
- Basic transaction submission
- Proof validation (structure only)
- Simple fee calculation
- REST API for user submissions

[Unreleased]: https://github.com/shadowpayapp/shadowpay-relayer-rs/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/shadowpayapp/shadowpay-relayer-rs/releases/tag/v0.1.0
