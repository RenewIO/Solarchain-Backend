# CHANGELOG

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Campaign creation and management endpoints
- USDC contribution processing via Stellar
- Basic analytics dashboard
- JWT authentication system
- Wallet integration (Freighter, Albedo)
- Redis caching layer

### Changed
- Initial project setup

### Fixed
- N/A

### Security
- N/A

## [0.1.0] - 2026-05-11

### Added
- Initial project setup
- Docker Compose development environment
- PostgreSQL database schema
- Redis cache configuration
- Basic project structure
- CI/CD workflows
- Documentation
- Contributing guidelines
- Security policies

---

## How to Use This CHANGELOG

When making changes, add entries under the [Unreleased] section. When releasing a new version:

1. Rename [Unreleased] to [X.Y.Z] - YYYY-MM-DD
2. Add new [Unreleased] section
3. Link to the release at the bottom

## Version Format

Use semantic versioning: MAJOR.MINOR.PATCH

- **MAJOR**: Breaking changes
- **MINOR**: New features (backwards compatible)
- **PATCH**: Bug fixes (backwards compatible)

## Change Categories

- **Added**: New features
- **Changed**: Changes to existing functionality
- **Deprecated**: Features to be removed soon
- **Removed**: Features that have been removed
- **Fixed**: Bug fixes
- **Security**: Security-related fixes

---

We appreciate all contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for details.
