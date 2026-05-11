# SolarChain Backend

<div align="center">

![Rust](https://img.shields.io/badge/Rust-1.75+-ce422b?logo=rust)
![License](https://img.shields.io/badge/License-MIT-blue)
[![Tests](https://github.com/RenewIO/Solarchain-Backend/actions/workflows/tests.yml/badge.svg)](https://github.com/RenewIO/Solarchain-Backend/actions)
[![Security](https://github.com/RenewIO/Solarchain-Backend/actions/workflows/security.yml/badge.svg)](https://github.com/RenewIO/Solarchain-Backend/actions)

**Blockchain-powered renewable energy crowdfunding backend**

[Overview](#overview) • [Quick Start](#quick-start) • [Documentation](#documentation) • [Contributing](#contributing)

</div>

---

## Overview

SolarChain Backend is a Rust-based API powering community-driven solar energy funding campaigns. It provides:

- 🌍 **Community Funding Pools** - Create and manage solar project campaigns
- ⛓️ **Stellar Integration** - Secure blockchain-based payments via Stellar/Soroban
- 📊 **Sustainability Analytics** - Track environmental impact metrics (CO₂ offsets, kWh generated)
- 🏆 **Contributor Leaderboards** - Gamified engagement system
- 🔐 **Wallet Authentication** - Support for Freighter, Albedo, and WalletConnect
- 📱 **QR Payment Support** - Scan-to-donate functionality
- 🚀 **Scalable Architecture** - Production-ready deployment with Docker

## Quick Start

### Prerequisites

- Rust 1.75+ ([Install](https://rustup.rs/))
- PostgreSQL 14+
- Redis 7+
- Docker & Docker Compose (optional)

### Local Development

1. **Clone the repository**
   ```bash
   git clone https://github.com/RenewIO/Solarchain-Backend.git
   cd Solarchain-Backend
   ```

2. **Set up environment variables**
   ```bash
   cp .env.example .env
   # Edit .env with your configuration
   ```

3. **Using Docker Compose (Recommended)**
   ```bash
   docker-compose up -d
   cargo run --dev
   ```

4. **Manual setup**
   ```bash
   # Start PostgreSQL and Redis
   brew services start postgresql redis  # macOS
   # or
   sudo systemctl start postgresql redis  # Linux

   # Run migrations
   sqlx migrate run

   # Start the server
   cargo run
   ```

5. **Verify installation**
   ```bash
   curl http://localhost:8000/health
   ```

The server will start on `http://localhost:8000`

## Documentation

- [API Documentation](docs/API.md) - REST API endpoints and examples
- [Architecture](docs/ARCHITECTURE.md) - System design and components
- [Database Schema](docs/DATABASE.md) - Data models and relationships
- [Smart Contracts](docs/SMART_CONTRACTS.md) - Soroban integration guide
- [Deployment](docs/DEPLOYMENT.md) - Production setup and DevOps
- [Contributing](CONTRIBUTING.md) - Development guidelines

## Project Structure

```
├── src/
│   ├── main.rs              # Application entry point
│   ├── config.rs            # Configuration management
│   ├── models/              # Data models
│   ├── handlers/            # HTTP request handlers
│   ├── services/            # Business logic
│   ├── blockchain/          # Stellar/Soroban integration
│   ├── db/                  # Database layer
│   └── utils/               # Utility functions
├── tests/                   # Integration tests
├── migrations/              # SQL migrations
├── Cargo.toml              # Rust dependencies
├── Dockerfile              # Container image
├── docker-compose.yml      # Local development stack
├── .env.example            # Environment template
└── docs/                   # Documentation
```

## Tech Stack

| Layer | Technology | Purpose |
|-------|-----------|---------|
| **Runtime** | Axum/Actix | Async web framework |
| **Language** | Rust | Type-safe, high-performance |
| **Database** | PostgreSQL | Primary data store |
| **Cache** | Redis | Session & query caching |
| **Blockchain** | Stellar SDK | Payment & transaction processing |
| **Smart Contracts** | Soroban | Campaign logic & fund management |
| **Container** | Docker | Deployment & consistency |

## Development Commands

```bash
# Run development server with Hot Reload
cargo watch -x "run --dev"

# Format code
cargo fmt

# Lint code
cargo clippy -- -D warnings

# Run tests
cargo test

# Run tests with coverage
cargo tarpaulin --out Html

# Build for production
cargo build --release

# Docker builds
docker build -t solarchain-backend:latest .
docker-compose build
```

## API Endpoints

### Health & Status
- `GET /health` - Server health check
- `GET /status` - Detailed status

### Campaigns
- `GET /campaigns` - List all campaigns
- `POST /campaigns` - Create campaign (Admin)
- `GET /campaigns/:id` - Get campaign details
- `PATCH /campaigns/:id` - Update campaign (Admin)

### Contributions
- `POST /contributions` - Submit contribution
- `GET /contributions/:id` - Get contribution details
- `GET /campaigns/:id/contributions` - List campaign contributions

### Analytics
- `GET /campaigns/:id/analytics` - Campaign impact metrics
- `GET /leaderboard` - Top contributors

### Wallet & Auth
- `POST /wallet/connect` - Connect wallet
- `POST /wallet/verify` - Verify signature

See [API Documentation](docs/API.md) for complete specification.

## Configuration

The application uses environment variables. See [.env.example](.env.example) for all available options:

```bash
# Server
SERVER_HOST=0.0.0.0
SERVER_PORT=8000

# Database
DATABASE_URL=postgresql://user:password@localhost/solarchain

# Redis
REDIS_URL=redis://localhost:6379

# Stellar
STELLAR_NETWORK=testnet
STELLAR_ENDPOINT=https://horizon-testnet.stellar.org

# Security
JWT_SECRET=your-secret-key
CORS_ORIGINS=http://localhost:3000
```

## Testing

```bash
# Run all tests
cargo test

# Run specific test
cargo test campaign::tests

# Run tests with output
cargo test -- --nocapture

# Run integration tests
cargo test --test '*' -- --nocapture
```

## Performance & Monitoring

- Response time targets: <100ms (p95)
- Error rate: <0.1%
- Cache hit rate: >80%

Monitor metrics via:
- Logs: `tail -f logs/solarchain.log`
- Metrics: `/metrics` endpoint (Prometheus format)

## Security

- All dependencies scanned via `cargo audit`
- OWASP Top 10 compliance
- SQL injection prevention (prepared statements)
- CORS configured per environment
- Rate limiting enabled
- JWT authentication for protected endpoints

See [SECURITY.md](SECURITY.md) for security policies and reporting vulnerabilities.

## Database

### Migrations

```bash
# Run all pending migrations
sqlx migrate run

# Create new migration
sqlx migrate add -r migration_name

# Revert last migration
sqlx migrate revert
```

### Schema

Key tables:
- `users` - Wallet addresses and profiles
- `campaigns` - Solar project campaigns
- `contributions` - Individual donations
- `milestones` - Campaign funding stages
- `sustainability_metrics` - Impact data

## Deployment

### Docker

```bash
# Build image
docker build -t solarchain-backend:1.0.0 .

# Run container
docker run -p 8000:8000 \
  -e DATABASE_URL=postgresql://... \
  -e REDIS_URL=redis://... \
  solarchain-backend:1.0.0
```

### Kubernetes

See [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) for Helm charts and K8s manifests.

### Environment-Specific Configs

- **Development**: Local PostgreSQL, Redis without auth
- **Staging**: Cloud resources, TLS enabled
- **Production**: Multi-region, monitoring, auto-scaling

## Contributing

We welcome contributions! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for:
- Development setup
- Code style guidelines
- Commit conventions
- Pull request process
- Code of conduct

## Community & Support

- **Issues**: [GitHub Issues](https://github.com/RenewIO/Solarchain-Backend/issues)
- **Discussions**: [GitHub Discussions](https://github.com/RenewIO/Solarchain-Backend/discussions)
- **Documentation**: [/docs](/docs)

## License

This project is licensed under the MIT License - see [LICENSE](LICENSE) file for details.

## Roadmap

- [ ] Phase 1: Core API & Campaign Management (Q1 2026)
- [ ] Phase 2: Smart Contracts & Blockchain Integration (Q2 2026)
- [ ] Phase 3: Analytics Dashboard & Leaderboards (Q3 2026)
- [ ] Phase 4: Mobile & QR Payment Support (Q4 2026)
- [ ] Phase 5: NFT Rewards & Gamification (2027)

## Maintainers

- **RenewIO Team** - Core development
- See [CONTRIBUTING.md](CONTRIBUTING.md#maintainers) for contact info

---

<div align="center">

Made with ❤️ for renewable energy

[Report Bug](https://github.com/RenewIO/Solarchain-Backend/issues/new) • [Request Feature](https://github.com/RenewIO/Solarchain-Backend/issues/new)

</div>