# API Documentation

## Overview

The SolarChain API provides RESTful endpoints for campaign management, contributions, wallet authentication, and analytics.

**Base URL**: `http://localhost:8000` (development) | `https://api.solarchain.dev` (production)

## Authentication

Most endpoints require JWT authentication. Include the token in the Authorization header:

```
Authorization: Bearer <jwt_token>
```

## Endpoints

### Authentication & Wallet

#### Connect Wallet
```http
POST /wallet/connect
Content-Type: application/json

{
  "address": "G...",
  "wallet_type": "freighter"
}
```

**Response**: `200 OK`
```json
{
  "challenge": "challenge_string",
  "expires_at": "2026-05-12T10:00:00Z"
}
```

#### Verify Signature
```http
POST /wallet/verify
Content-Type: application/json

{
  "address": "G...",
  "signature": "signature_hex",
  "challenge": "challenge_string"
}
```

**Response**: `200 OK`
```json
{
  "token": "jwt_token",
  "expires_at": "2026-05-12T10:00:00Z",
  "user": {
    "address": "G...",
    "username": "solar_contributor"
  }
}
```

### Campaigns

#### List Campaigns
```http
GET /campaigns?status=active&limit=20&offset=0
Authorization: Bearer <token>
```

**Response**: `200 OK`
```json
{
  "data": [
    {
      "id": "campaign_123",
      "title": "Solar School Initiative",
      "location": "Kenya",
      "funding_goal_usdc": 50000,
      "current_funding_usdc": 25000,
      "status": "active",
      "progress_percentage": 50,
      "created_at": "2026-05-01T00:00:00Z",
      "deadline": "2026-06-01T00:00:00Z"
    }
  ],
  "total": 45,
  "limit": 20,
  "offset": 0
}
```

#### Get Campaign Details
```http
GET /campaigns/{campaign_id}
Authorization: Bearer <token>
```

**Response**: `200 OK`
```json
{
  "id": "campaign_123",
  "title": "Solar School Initiative",
  "description": "Providing solar energy to rural schools",
  "location": "Kenya",
  "funding_goal_usdc": 50000,
  "current_funding_usdc": 25000,
  "status": "active",
  "progress_percentage": 50,
  "expected_energy_output_kwh": 50000,
  "estimated_co2_offset_tons": 15,
  "estimated_homes_powered": 10,
  "created_at": "2026-05-01T00:00:00Z",
  "deadline": "2026-06-01T00:00:00Z",
  "creator": {
    "address": "G...",
    "username": "solar_org"
  },
  "milestones": [
    {
      "id": "milestone_1",
      "title": "Site Preparation",
      "target_amount_usdc": 10000,
      "status": "completed",
      "completion_date": "2026-05-15T00:00:00Z"
    }
  ]
}
```

#### Create Campaign (Admin Only)
```http
POST /campaigns
Authorization: Bearer <admin_token>
Content-Type: application/json

{
  "title": "Solar School Initiative",
  "description": "Providing solar energy to rural schools",
  "location": "Kenya",
  "funding_goal_usdc": 50000,
  "deadline": "2026-06-01T00:00:00Z",
  "expected_energy_output_kwh": 50000,
  "creator_address": "G..."
}
```

**Response**: `201 Created`
```json
{
  "id": "campaign_123",
  "title": "Solar School Initiative",
  "status": "pending",
  "created_at": "2026-05-11T10:00:00Z"
}
```

### Contributions

#### Submit Contribution
```http
POST /contributions
Authorization: Bearer <token>
Content-Type: application/json

{
  "campaign_id": "campaign_123",
  "amount_usdc": 100,
  "contributor_address": "G..."
}
```

**Response**: `201 Created`
```json
{
  "id": "contribution_456",
  "campaign_id": "campaign_123",
  "amount_usdc": 100,
  "status": "processing",
  "transaction_hash": "tx_hash_...",
  "created_at": "2026-05-11T10:00:00Z"
}
```

#### Get Contribution
```http
GET /contributions/{contribution_id}
Authorization: Bearer <token>
```

**Response**: `200 OK`
```json
{
  "id": "contribution_456",
  "campaign_id": "campaign_123",
  "contributor_address": "G...",
  "amount_usdc": 100,
  "status": "confirmed",
  "transaction_hash": "tx_hash_...",
  "confirmed_at": "2026-05-11T10:01:00Z",
  "created_at": "2026-05-11T10:00:00Z"
}
```

#### Get Campaign Contributions
```http
GET /campaigns/{campaign_id}/contributions?limit=20&offset=0
Authorization: Bearer <token>
```

**Response**: `200 OK`
```json
{
  "data": [
    {
      "id": "contribution_456",
      "contributor_address": "G...",
      "amount_usdc": 100,
      "status": "confirmed",
      "created_at": "2026-05-11T10:00:00Z"
    }
  ],
  "total": 250,
  "limit": 20,
  "offset": 0
}
```

### Analytics

#### Get Campaign Analytics
```http
GET /campaigns/{campaign_id}/analytics
Authorization: Bearer <token>
```

**Response**: `200 OK`
```json
{
  "campaign_id": "campaign_123",
  "total_contributors": 250,
  "total_funding_usdc": 25000,
  "average_contribution_usdc": 100,
  "progress_percentage": 50,
  "days_remaining": 21,
  "expected_energy_output_kwh": 50000,
  "estimated_co2_offset_tons": 15,
  "estimated_homes_powered": 10,
  "impact_metrics": {
    "co2_offset_per_contribution_kg": 60,
    "kwh_per_contribution": 200
  }
}
```

### Leaderboard

#### Get Top Contributors
```http
GET /leaderboard?limit=10&timeframe=all_time
Authorization: Bearer <token>
```

**Response**: `200 OK`
```json
{
  "data": [
    {
      "rank": 1,
      "contributor_address": "G...",
      "total_contributed_usdc": 5000,
      "total_impact_score": 950,
      "campaigns_contributed": 15,
      "badges": ["platinum_contributor", "impact_leader"]
    }
  ],
  "timeframe": "all_time",
  "generated_at": "2026-05-11T10:00:00Z"
}
```

### Health & Status

#### Health Check
```http
GET /health
```

**Response**: `200 OK`
```json
{
  "status": "healthy",
  "timestamp": "2026-05-11T10:00:00Z",
  "version": "0.1.0"
}
```

#### Server Status
```http
GET /status
```

**Response**: `200 OK`
```json
{
  "status": "running",
  "database": "connected",
  "cache": "connected",
  "blockchain": "connected",
  "uptime_seconds": 3600
}
```

## Error Responses

All errors follow this format:

```json
{
  "error": {
    "code": "INVALID_REQUEST",
    "message": "Invalid request parameters",
    "details": "amount_usdc must be greater than 0"
  }
}
```

### Common Error Codes

| Code | Status | Description |
|------|--------|-------------|
| `INVALID_REQUEST` | 400 | Invalid request parameters |
| `UNAUTHORIZED` | 401 | Missing or invalid authentication |
| `FORBIDDEN` | 403 | Insufficient permissions |
| `NOT_FOUND` | 404 | Resource not found |
| `CONFLICT` | 409 | Resource already exists |
| `RATE_LIMIT_EXCEEDED` | 429 | Too many requests |
| `INTERNAL_ERROR` | 500 | Internal server error |
| `SERVICE_UNAVAILABLE` | 503 | Service temporarily unavailable |

## Rate Limiting

- **Unauthenticated**: 10 requests/minute
- **Authenticated**: 100 requests/minute
- **Admin**: 1000 requests/minute

Rate limit information is included in response headers:
```
X-RateLimit-Limit: 100
X-RateLimit-Remaining: 95
X-RateLimit-Reset: 1651234567
```

## Pagination

List endpoints support pagination with:
- `limit`: Number of items (default: 20, max: 100)
- `offset`: Number of items to skip (default: 0)

## Filtering & Sorting

Campaigns can be filtered by:
- `status`: active, completed, cancelled
- `location`: Geographic location
- `created_after`: ISO timestamp
- `created_before`: ISO timestamp

Sort by:
- `created_at`: Creation date
- `funding_progress`: Funding percentage
- `deadline`: Campaign deadline

## Webhooks

Webhooks can be configured to receive real-time updates:

```http
POST /webhooks/subscribe
Authorization: Bearer <admin_token>
Content-Type: application/json

{
  "url": "https://example.com/webhook",
  "events": ["contribution.created", "campaign.completed"],
  "secret": "webhook_secret"
}
```

Events:
- `campaign.created`
- `campaign.completed`
- `campaign.cancelled`
- `contribution.created`
- `contribution.confirmed`
- `milestone.reached`

See [CONTRIBUTING.md](../CONTRIBUTING.md) for SDK and example implementations.
