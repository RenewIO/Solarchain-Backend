# Architecture

## System Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                        Frontend (Next.js)                        │
└─────────────────────────────────────────────────────────────────┘
                                  ↓
┌─────────────────────────────────────────────────────────────────┐
│                   API Gateway (reverse proxy)                    │
│                                                                   │
│  ├─ Load Balancing                                               │
│  ├─ Rate Limiting                                                │
│  └─ CORS / Security Headers                                      │
└─────────────────────────────────────────────────────────────────┘
                                  ↓
┌─────────────────────────────────────────────────────────────────┐
│              SolarChain Backend API (Rust/Axum)                  │
│                                                                   │
│  ├─ Authentication Layer                                         │
│  │  ├─ JWT Token Management                                      │
│  │  ├─ Wallet Verification                                       │
│  │  └─ Role-Based Access Control                                 │
│  │                                                                │
│  ├─ HTTP Handlers                                                │
│  │  ├─ /campaigns                                                │
│  │  ├─ /contributions                                            │
│  │  ├─ /wallet                                                   │
│  │  └─ /analytics                                                │
│  │                                                                │
│  ├─ Business Logic (Services)                                    │
│  │  ├─ CampaignService                                           │
│  │  ├─ ContributionService                                       │
│  │  ├─ AnalyticsService                                          │
│  │  ├─ WalletService                                             │
│  │  └─ BlockchainService                                         │
│  │                                                                │
│  └─ Data Models                                                  │
│     ├─ Campaign                                                   │
│     ├─ Contribution                                              │
│     ├─ User                                                       │
│     └─ Milestone                                                  │
└─────────────────────────────────────────────────────────────────┘
          ↓                           ↓                          ↓
    ┌──────────┐              ┌──────────┐          ┌──────────────────┐
    │PostgreSQL│              │  Redis   │          │ Stellar Blockchain│
    │          │              │          │          │   + Soroban       │
    │ - User   │              │- Sessions│          │                   │
    │ - Campaign
    │- Cache  │          │- Campaign Contracts│
    │ - Contrib│              │- Tokens │          │- USDC Transfers   │
    │   │- Locks │  │- Token Validation│
    │ - Metrics│              │- Queues │          │- Milestone mgmt   │
    └──────────┘              └──────────┘          └──────────────────┘
```

## Component Architecture

### 1. API Layer (Handlers)
Axum-based HTTP handlers that:
- Receive and validate requests
- Call appropriate services
- Format responses
- Handle CORS and security headers

**Key Files**:
- `handlers/campaigns.rs`
- `handlers/contributions.rs`
- `handlers/wallet.rs`
- `handlers/analytics.rs`

### 2. Service Layer
Business logic orchestration:
- Campaign creation and management
- Contribution processing
- Analytics calculations
- Blockchain interactions

**Key Files**:
- `services/campaign_service.rs`
- `services/contribution_service.rs`
- `services/analytics_service.rs`
- `services/blockchain_service.rs`

### 3. Data Layer
Database abstraction:
- SQLx for type-safe queries
- Repository pattern for data access
- Connection pooling
- Migration management

**Key Files**:
- `db/postgres.rs`
- `db/repositories/campaign_repo.rs`
- `db/repositories/contribution_repo.rs`

### 4. Blockchain Layer
Stellar/Soroban integration:
- Transaction signing and verification
- Smart contract interactions
- USDC payment processing
- On-chain data recording

**Key Files**:
- `blockchain/stellar_client.rs`
- `blockchain/soroban_client.rs`
- `blockchain/contracts.rs`

### 5. Cache Layer (Redis)
Performance optimization:
- Session management
- Campaign data caching
- Query result caching
- Rate limiting state

### 6. Models
Domain models:
- Campaign
- Contribution
- User
- Milestone
- Sustainability Metrics

## Data Flow

### Contribution Flow
```
1. User initiates contribution via frontend
   ↓
2. Backend receives POST /contributions
   ↓
3. Validate request (amount, campaign exists, etc.)
   ↓
4. Create pending Contribution record
   ↓
5. Call BlockchainService to process payment
   ├─ Validate wallet
   ├─ Sign transaction with Soroban
   └─ Submit to Stellar network
   ↓
6. Wait for blockchain confirmation
   ↓
7. Update Contribution status to "confirmed"
   ↓
8. Update Campaign funding progress
   ↓
9. Calculate and store impact metrics
   ↓
10. Return confirmation to user
```

### Analytics Flow
```
1. User requests GET /campaigns/{id}/analytics
   ↓
2. Check Redis cache for recent data (TTL: 1 hour)
   ↓
3. If cached, return cached data
   ↓
4. If not cached or expired:
   ├─ Query Campaign from database
   ├─ Query Contributions from database
   ├─ Calculate metrics (CO₂ offset, kWh, etc.)
   ├─ Store in Redis cache
   └─ Return to user
```

## Authentication & Authorization

### JWT Flow
```
1. User connects wallet → GET challenge
2. User signs challenge with wallet → POST verify signature
3. Backend validates signature
4. Backend issues JWT with claims:
   {
     "address": "G...",
     "role": "user|admin",
     "exp": calculated_expiry
   }
5. User includes JWT in Authorization header for subsequent requests
```

### Authorization Levels
- **Public**: Health, status endpoints (no auth required)
- **User**: Campaign browsing, contributions (user auth required)
- **Admin**: Campaign creation, approvals (admin auth required)

## Database Schema

### Core Tables
- `users` - Wallet addresses and profiles
- `campaigns` - Project campaigns
- `contributions` - Individual donations
- `milestones` - Campaign funding stages
- `sustainability_metrics` - Impact data

### Relationships
```
user ← campaigns (one-to-many)
campaign ← contributions (one-to-many)
campaign ← milestones (one-to-many)
contribution → user (many-to-one)
```

## Caching Strategy

### Redis Keys
```
campaign:{id}              - Campaign data (TTL: 1 hour)
campaign:{id}:analytics    - Precalculated metrics (TTL: 1 hour)
contribution:{id}          - Contribution details (TTL: 15 min)
user:{address}             - User profile (TTL: 24 hours)
session:{token}            - Session data (TTL: configurable)
```

### Cache Invalidation
- On write operations, invalidate related cache
- Periodic TTL-based expiration
- Manual invalidation for admin operations

## Performance Optimizations

### Database
- Connection pooling (20 connections)
- Query optimization with indexes
- Prepared statements via SQLx
- Read replicas for analytics queries

### Caching
- Redis for hot data
- Query result caching
- Session caching

### Async Operations
- Tokio runtime for concurrent handling
- Async database queries
- Background task processing for heavy operations

## Security Architecture

### Input Validation
- Schema validation on all endpoints
- Address format validation
- Amount range validation
- SQL injection prevention (prepared statements)

### Authentication
- JWT token validation
- Wallet signature verification
- Rate limiting per IP/user

### Data Protection
- Secrets in environment variables
- Encrypted connections (TLS/SSL)
- Password hashing (Argon2)
- No sensitive data in logs

## Deployment Architecture

### Development
- Local Docker Compose setup
- Hot reload with Cargo Watch
- Optional local Stellar testnet node

### Staging
- Cloud-deployed containers
- Staging Stellar testnet
- Performance monitoring

### Production
- Multi-instance load balancing
- Kubernetes orchestration
- Stellar mainnet for real transactions
- Full monitoring and alerting

## Error Handling

Consistent error handling throughout:
```rust
Result<T, ApiError>
```

Error types:
- Validation errors (400)
- Authentication errors (401)
- Authorization errors (403)
- Not found errors (404)
- Conflict errors (409)
- Internal errors (500)

## Monitoring & Observability

### Metrics
- HTTP request latency
- Database query times
- Cache hit rates
- Blockchain transaction success rate

### Logging
- Structured JSON logging
- Different log levels per environment
- Request/response logging
- Error tracking

### Tracing
- Request tracking across services
- Blockchain transaction tracing

## Scalability Considerations

- Stateless service design (easily horizontal scalable)
- Database connection pooling
- Cache layer for high-traffic data
- Async task processing for heavy operations
- CDN for static assets

See [DEPLOYMENT.md](DEPLOYMENT.md) for production scaling strategies.
