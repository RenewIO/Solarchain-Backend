# Database Schema & Design

## Overview

SolarChain uses PostgreSQL as the primary data store. All database interactions are through SQLx with full type checking at compile time.

## Database Diagram

```
┌──────────────────┐
│      users       │
├──────────────────┤
│ id (PK)          │
│ address (UQ)     │ ← Stellar wallet address
│ username         │
│ avatar_url       │
│ bio              │
│ created_at       │
│ updated_at       │
└──────────────────┘
        ↑
        │ 1:N
        │
┌──────────────────────────────┐
│       campaigns              │
├──────────────────────────────┤
│ id (PK)                      │
│ creator_id (FK) → users.id   │
│ title                        │
│ description                  │
│ location                     │
│ funding_goal_usdc            │
│ current_funding_usdc         │
│ status                       │
│ created_at                   │
│ deadline                     │
│ expected_energy_kwh          │
│ contract_address             │
└──────────────────────────────┘
        ↑
        │ 1:N
        ├─────────────────┬──────────────────────┐
        │                 │                      │
┌──────────────┐  ┌─────────────────┐  ┌──────────────────┐
│ contributions│  │   milestones    │  │sustainability_   │
├──────────────┤  ├─────────────────┤  │metrics           │
│ id (PK)      │  │ id (PK)         │  ├──────────────────┤
│ campaign_id  │  │ campaign_id (FK)│  │ id (PK)          │
│ user_id (FK) │  │ title           │  │ campaign_id (FK) │
│ amount_usdc  │  │ description     │  │ kwh_generated    │
│ status       │  │ target_amount   │  │ co2_offset_kg    │
│ tx_hash      │  │ status          │  │ homes_powered    │
│ created_at   │  │ completion_date │  │ created_at       │
│ updated_at   │  └─────────────────┘  │ updated_at       │
└──────────────┘                       └──────────────────┘
```

## Table Definitions

### users
```sql
CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    address VARCHAR(56) NOT NULL UNIQUE,
    username VARCHAR(128),
    avatar_url VARCHAR(255),
    bio TEXT,
    role VARCHAR(20) DEFAULT 'user',
    is_verified BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_users_address ON users(address);
CREATE INDEX idx_users_created_at ON users(created_at);
```

**Columns**:
- `id`: Unique user identifier
- `address`: Stellar wallet address (56 characters)
- `username`: Display name
- `avatar_url`: Profile picture URL
- `bio`: User biography
- `role`: user, admin, moderator
- `is_verified`: Email/wallet verification status
- `created_at`, `updated_at`: Timestamps

### campaigns
```sql
CREATE TABLE campaigns (
    id BIGSERIAL PRIMARY KEY,
    creator_id BIGINT NOT NULL REFERENCES users(id),
    title VARCHAR(256) NOT NULL,
    description TEXT NOT NULL,
    location VARCHAR(128),
    funding_goal_usdc DECIMAL(18, 2) NOT NULL,
    current_funding_usdc DECIMAL(18, 2) DEFAULT 0,
    status VARCHAR(20) DEFAULT 'pending',
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    deadline TIMESTAMP WITH TIME ZONE,
    expected_energy_kwh DECIMAL(15, 2),
    estimated_co2_offset_tons DECIMAL(10, 2),
    estimated_homes_powered INTEGER,
    contract_address VARCHAR(56),
    metadata JSONB,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_campaigns_status ON campaigns(status);
CREATE INDEX idx_campaigns_creator_id ON campaigns(creator_id);
CREATE INDEX idx_campaigns_created_at ON campaigns(created_at);
CREATE INDEX idx_campaigns_deadline ON campaigns(deadline);
CREATE INDEX idx_campaigns_location ON campaigns(location);
```

**Columns**:
- `id`: Unique campaign identifier
- `creator_id`: Campaign creator (references users)
- `title`: Campaign name
- `description`: Full campaign description
- `location`: Geographic location
- `funding_goal_usdc`: Target funding amount
- `current_funding_usdc`: Current raised amount
- `status`: pending, active, completed, cancelled
- `deadline`: Campaign funding deadline
- `expected_energy_kwh`: Expected solar output
- `estimated_co2_offset_tons`: CO₂ reduction estimate
- `estimated_homes_powered`: Number of homes to be powered
- `contract_address`: Soroban contract address
- `metadata`: Additional JSON data (images, links, etc.)

### contributions
```sql
CREATE TABLE contributions (
    id BIGSERIAL PRIMARY KEY,
    campaign_id BIGINT NOT NULL REFERENCES campaigns(id),
    contributor_id BIGINT NOT NULL REFERENCES users(id),
    amount_usdc DECIMAL(18, 2) NOT NULL,
    status VARCHAR(20) DEFAULT 'processing',
    transaction_hash VARCHAR(255),
    on_chain_timestamp TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    confirmed_at TIMESTAMP WITH TIME ZONE,
    metadata JSONB
);

CREATE INDEX idx_contributions_campaign_id ON contributions(campaign_id);
CREATE INDEX idx_contributions_contributor_id ON contributions(contributor_id);
CREATE INDEX idx_contributions_status ON contributions(status);
CREATE INDEX idx_contributions_created_at ON contributions(created_at);
CREATE INDEX idx_contributions_tx_hash ON contributions(transaction_hash);
```

**Columns**:
- `id`: Unique contribution identifier
- `campaign_id`: Associated campaign
- `contributor_id`: Contributing user
- `amount_usdc`: Contribution amount
- `status`: processing, pending, confirmed, failed
- `transaction_hash`: Blockchain transaction ID
- `on_chain_timestamp`: When confirmed on-chain
- `metadata`: Additional data (wallet type, etc.)

### milestones
```sql
CREATE TABLE milestones (
    id BIGSERIAL PRIMARY KEY,
    campaign_id BIGINT NOT NULL REFERENCES campaigns(id),
    title VARCHAR(256) NOT NULL,
    description TEXT,
    target_amount_usdc DECIMAL(18, 2),
    status VARCHAR(20) DEFAULT 'pending',
    completion_date TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    metadata JSONB
);

CREATE INDEX idx_milestones_campaign_id ON milestones(campaign_id);
CREATE INDEX idx_milestones_status ON milestones(status);
```

**Columns**:
- `id`: Unique milestone identifier
- `campaign_id`: Associated campaign
- `title`: Milestone name
- `description`: Milestone details
- `target_amount_usdc`: Funding target for this milestone
- `status`: pending, in_progress, completed, failed
- `completion_date`: When milestone was reached

### sustainability_metrics
```sql
CREATE TABLE sustainability_metrics (
    id BIGSERIAL PRIMARY KEY,
    campaign_id BIGINT NOT NULL REFERENCES campaigns(id),
    kwh_generated DECIMAL(15, 2),
    co2_offset_kg DECIMAL(12, 2),
    homes_powered INTEGER,
    measurement_date TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    metadata JSONB
);

CREATE INDEX idx_metrics_campaign_id ON sustainability_metrics(campaign_id);
CREATE INDEX idx_metrics_measurement_date ON sustainability_metrics(measurement_date);
```

**Columns**:
- `id`: Unique metric identifier
- `campaign_id`: Associated campaign
- `kwh_generated`: Kilowatt-hours generated
- `co2_offset_kg`: CO₂ offset in kilograms
- `homes_powered`: Number of homes powered
- `measurement_date`: When data was measured

## Migrations

Migrations are version-controlled in the `migrations/` directory using SQLx.

```bash
# Run migrations
sqlx migrate run

# Create new migration
sqlx migrate add -r migration_name

# Revert last migration
sqlx migrate revert
```

## Performance Considerations

### Indexes
- Primary key on `id`
- Foreign keys indexed for joins
- Status columns indexed for filtering
- Timestamp columns indexed for range queries
- Wallet address indexed for lookups

### Query Optimization
- Use prepared statements (SQLx)
- Limit query result sets with pagination
- Cache frequently accessed data
- Use read replicas for analytics queries

### Denormalization
Some denormalized fields for performance:
- `current_funding_usdc` on campaigns (updated on each contribution)
- `estimated_co2_offset_tons` cached from calculations

## Data Integrity

### Constraints
- Foreign key constraints for referential integrity
- NOT NULL constraints on required fields
- UNIQUE constraint on wallet addresses
- CHECK constraints on amounts (> 0)

### Data Types
- `BIGSERIAL` for auto-incrementing IDs
- `DECIMAL(18, 2)` for financial amounts (to avoid floating-point errors)
- `TIMESTAMP WITH TIME ZONE` for all dates
- `VARCHAR` with length limits for text fields
- `JSONB` for flexible metadata

## Backup Strategy

```bash
# Full backup
pg_dump solarchain > backup_$(date +%Y%m%d).sql

# Restore
psql solarchain < backup_20260511.sql

# Continuous backup (production)
# Use WAL archiving or managed database backups
```

## Connection Pool Configuration

```
- Pool size: 20 connections
- Idle timeout: 5 minutes
- Connection timeout: 10 seconds
- Statement cache size: 10
```

## Monitoring Queries

### Slow Query Log
```sql
CREATE EXTENSION pg_stat_statements;
SELECT query, calls, mean_time FROM pg_stat_statements 
ORDER BY mean_time DESC LIMIT 10;
```

### Index Usage
```sql
SELECT schemaname, tablename, indexname, idx_scan 
FROM pg_stat_user_indexes 
ORDER BY idx_scan DESC;
```

### Table Sizes
```sql
SELECT tablename, pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename))
FROM pg_tables 
WHERE schemaname != 'pg_catalog' 
ORDER BY pg_total_relation_size(schemaname||'.'||tablename) DESC;
```

## Data Retention

- User profiles: Retained indefinitely (can be anonymized on request)
- Campaigns: Retained indefinitely
- Contributions: Retained indefinitely (immutable blockchain record)
- Sessions: Auto-expire (24 hours default)
- Logs: 30-day retention
