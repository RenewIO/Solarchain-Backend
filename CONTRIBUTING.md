# Contributing to SolarChain Backend

First, thank you for your interest in contributing to SolarChain! We're excited to have you join our community. This document provides guidelines and instructions for contributing.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Workflow](#development-workflow)
- [Coding Standards](#coding-standards)
- [Commit Conventions](#commit-conventions)
- [Pull Request Process](#pull-request-process)
- [Testing Requirements](#testing-requirements)
- [Documentation](#documentation)
- [Security](#security)
- [Recognition](#recognition)

## Code of Conduct

This project adheres to the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code. Please report unacceptable behavior to core@renewio.dev.

## Getting Started

### Prerequisites

- Rust 1.75+ ([Install](https://rustup.rs/))
- PostgreSQL 14+
- Redis 7+
- Git

### 1. Fork & Clone

```bash
# Fork on GitHub, then clone your fork
git clone https://github.com/YOUR_USERNAME/Solarchain-Backend.git
cd Solarchain-Backend

# Add upstream remote
git remote add upstream https://github.com/RenewIO/Solarchain-Backend.git
```

### 2. Set Up Development Environment

```bash
# Copy environment template
cp .env.example .env

# Using Docker Compose (recommended)
docker-compose up -d

# Install Rust tools
rustup component add rustfmt clippy
cargo install cargo-watch cargo-audit
```

### 3. Verify Setup

```bash
cargo build
cargo test
curl http://localhost:8000/health
```

## Development Workflow

### Create a Feature Branch

```bash
# Update main from upstream
git fetch upstream
git checkout main
git merge upstream/main

# Create feature branch
git checkout -b feature/your-feature-name
```

### Branch Naming Convention

- `feature/description` - New features
- `fix/description` - Bug fixes
- `docs/description` - Documentation
- `refactor/description` - Code refactoring
- `perf/description` - Performance improvements
- `test/description` - Test additions

**Example:**
```bash
git checkout -b feature/campaign-milestone-tracking
git checkout -b fix/wallet-validation-issue
```

### Development Loop

```bash
# Watch mode for fast iteration
cargo watch -x check -x test

# In another terminal, run the server
cargo run

# Format & lint before committing
cargo fmt
cargo clippy -- -D warnings
```

## Coding Standards

### Rust Style Guide

We follow the [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/) and enforce it with:

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Lint code
cargo clippy -- -D warnings
```

### Code Quality Standards

1. **Type Safety**: Leverage Rust's type system. Avoid `unwrap()` in production code.

2. **Error Handling**: Use `Result<T, E>` and proper error propagation

   ```rust
   // Good
   async fn create_campaign(data: &CampaignData) -> Result<Campaign, ApiError> {
       let campaign = validate_campaign(data)?;
       db::insert(&campaign).await?;
       Ok(campaign)
   }

   // Avoid
   let campaign = validate_campaign(data).unwrap();
   ```

3. **Async/Await**: Use async consistently for I/O operations

   ```rust
   async fn get_campaign(&self, id: &str) -> Result<Campaign, DbError> {
       self.db.get(id).await
   }
   ```

4. **Testing**: Write tests for all public functions

   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;

       #[tokio::test]
       async fn test_campaign_creation() {
           let campaign = create_campaign(valid_data()).await.unwrap();
           assert_eq!(campaign.state, CampaignState::Active);
       }
   }
   ```

5. **Documentation**: Add doc comments to public APIs

   ```rust
   /// Creates a new funding campaign for a solar project.
   ///
   /// # Arguments
   /// * `data` - Campaign creation data
   ///
   /// # Returns
   /// The created campaign, or an error if validation fails
   pub async fn create_campaign(data: &CampaignData) -> Result<Campaign, ApiError> {
       // implementation
   }
   ```

### File Organization

```
src/
├── main.rs                    # Entry point
├── config.rs                  # Configuration
├── models/                    # Data models
│   ├── mod.rs
│   ├── campaign.rs
│   ├── contribution.rs
│   └── user.rs
├── handlers/                  # HTTP handlers
│   ├── mod.rs
│   ├── campaigns.rs
│   └── contributions.rs
├── services/                  # Business logic
│   ├── mod.rs
│   ├── campaign_service.rs
│   └── analytics_service.rs
├── blockchain/               # Stellar integration
│   ├── mod.rs
│   └── stellar_client.rs
├── db/                        # Database layer
│   ├── mod.rs
│   └── postgres.rs
└── utils/                     # Utilities
    ├── mod.rs
    └── validation.rs
```

## Commit Conventions

We follow [Conventional Commits](https://www.conventionalcommits.org/) for clear commit history:

```
<type>[optional scope]: <description>

[optional body]

[optional footer]
```

### Commit Types

- **feat**: New feature
- **fix**: Bug fix
- **docs**: Documentation changes
- **style**: Code style (formatting, semicolons)
- **refactor**: Code refactoring without feature/fix
- **perf**: Performance improvements
- **test**: Test additions or changes
- **ci**: CI/CD configuration
- **chore**: Build, dependencies, etc.

### Examples

```bash
# Feature
git commit -m "feat(campaigns): add milestone-based fund release"

# Bug fix
git commit -m "fix(wallet): handle invalid Stellar address format"

# Documentation
git commit -m "docs(api): add campaign endpoints reference"

# Multiple line commit
git commit -m "refactor(services): extract analytics logic to separate module

- Moved campaign analytics to dedicated service
- Improved query performance by 40%
- Added comprehensive tests for analytics engine

Closes #123"
```

## Pull Request Process

### Before Creating a PR

1. **Update your branch**
   ```bash
   git fetch upstream
   git rebase upstream/main
   ```

2. **Test locally**
   ```bash
   cargo fmt
   cargo clippy -- -D warnings
   cargo test
   ```

3. **Check for common issues**
   ```bash
   cargo audit  # Security vulnerabilities
   cargo check  # Compilation errors
   ```

### Creating a PR

1. Push to your fork
   ```bash
   git push origin feature/your-feature-name
   ```

2. Go to [GitHub](https://github.com/RenewIO/Solarchain-Backend)

3. Click "New Pull Request"

4. Fill in the PR template:
   - Clear title (follows commit conventions)
   - Description of changes
   - Reference related issues (#123)
   - Screenshot/demo if applicable
   - Checklist items

### PR Title Format

```
feat(campaigns): add milestone validation
fix(wallet): resolve Stellar address parsing
docs: update deployment guide
```

### Review Process

- Automated checks must pass (tests, formatting, security scan)
- Requires at least 1 approval from maintainers
- Address review feedback promptly
- Squash commits before merge: `git rebase -i upstream/main`

## Testing Requirements

### Test Coverage

- Aim for >80% code coverage on new features
- All public functions must have tests
- Integration tests for critical flows

### Running Tests

```bash
# All tests
cargo test

# Specific module
cargo test campaign::

# With output
cargo test -- --nocapture

# Coverage report
cargo tarpaulin --out Html --output-dir coverage
```

### Test Structure

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;

    #[tokio::test]
    async fn test_valid_campaign_creation() {
        let data = valid_campaign_data();
        let result = create_campaign(&data).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_invalid_campaign_rejected() {
        let data = invalid_campaign_data();
        let result = create_campaign(&data).await;
        assert!(result.is_err());
    }
}
```

## Documentation

### Code Documentation

Add doc comments to all public items:

```rust
/// Processes a contribution and records it on-chain.
///
/// # Arguments
/// * `contribution` - Contribution data
/// * `wallet_address` - Contributor's wallet address
///
/// # Returns
/// Transaction hash on success
///
/// # Errors
/// Returns `ContributionError` if:
/// - Contribution amount is invalid
/// - Campaign is not accepting contributions
/// - Blockchain transaction fails
pub async fn process_contribution(
    contribution: &Contribution,
    wallet_address: &str,
) -> Result<String, ContributionError> {
    // implementation
}
```

### API Documentation

Document endpoints with:
- Purpose and description
- Request/response examples
- Error codes
- Authentication requirements

See [docs/API.md](docs/API.md) for template.

### Architecture Documentation

For significant changes:
- Update [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Include diagrams using Mermaid or PlantUML
- Explain design decisions

## Security

### Security Considerations

1. **Dependencies**: Keep dependencies updated
   ```bash
   cargo update --dry-run
   cargo audit
   ```

2. **Input Validation**: Always validate external inputs
   ```rust
   pub fn validate_wallet_address(address: &str) -> Result<(), ValidationError> {
       if address.len() != 56 {
           return Err(ValidationError::InvalidLength);
       }
       // more validation
       Ok(())
   }
   ```

3. **Sensitive Data**: Never log passwords, keys, tokens
   ```rust
   // Good - no sensitive data in logs
   info!("User authenticated: {}", user_id);

   // Bad
   debug!("API key: {}", api_key);
   ```

### Reporting Vulnerabilities

**Report security issues to**: security@renewio.dev

Do NOT open public GitHub issues for security vulnerabilities. See [SECURITY.md](SECURITY.md) for details.

## Recognition

### Contributors

All contributors are recognized in [CONTRIBUTORS.md](CONTRIBUTORS.md) and the GitHub contributors page.

### Contribution Recognition

| Type | Recognition |
|------|-------------|
| Bug reports | Mentioned in issue |
| Documentation | Listed in docs |
| Code contributions | Contributor badge |
| Major features | Release notes highlight |

## Getting Help

- **Questions**: [GitHub Discussions](https://github.com/RenewIO/Solarchain-Backend/discussions)
- **Bugs**: [GitHub Issues](https://github.com/RenewIO/Solarchain-Backend/issues)
- **Documentation**: See [/docs](/docs)
- **Chat**: Join our [Discord community](https://discord.gg/renewio)

## Maintainers

- **Lead**: @renewio-core
- **Maintainers**: See [MAINTAINERS.md](MAINTAINERS.md)

---

Thank you for contributing to SolarChain! Together, we're making renewable energy financing accessible and transparent. 🌍⚡
