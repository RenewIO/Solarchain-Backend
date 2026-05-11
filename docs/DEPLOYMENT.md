# Deployment Guide

## Environments

SolarChain supports three deployment environments:

| Environment | Network | Blockchain | SSL | Database | Scale |
|---|---|---|---|---|---|
| Development | Local | Testnet | No | Local PostgreSQL | Single |
| Staging | Cloud provider | Testnet | Yes | Managed DB | Multi-instance |
| Production | Multiple regions | Public | Yes | Multi-region DB | Auto-scaling |

## Local Development

### Prerequisites
- Docker & Docker Compose
- Rust 1.75+
- PostgreSQL 14+
- Redis 7+

### Quick Start

```bash
# Clone repository
git clone https://github.com/RenewIO/Solarchain-Backend.git
cd Solarchain-Backend

# Start services
docker-compose up -d

# Run migrations
sqlx migrate run

# Start development server
cargo run --dev

# Verify
curl http://localhost:8000/health
```

### Development Workflow

```bash
# Watch for changes and rebuild
cargo watch -x check -x test

# Format code
cargo fmt

# Lint
cargo clippy -- -D warnings

# Stop services
docker-compose down
```

## Staging Deployment

### Using Docker

```bash
# Build image
docker build -t solarchain-backend:staging .

# Tag for registry
docker tag solarchain-backend:staging \
  registry.example.com/solarchain-backend:staging

# Push to registry
docker push registry.example.com/solarchain-backend:staging
```

### Deploy to Cloud (AWS ECS Example)

```bash
# Create ECS cluster
aws ecs create-cluster --cluster-name solarchain-staging

# Register task definition
aws ecs register-task-definition \
  --cli-input-json file://ecs-task-definition.json

# Create service
aws ecs create-service \
  --cluster solarchain-staging \
  --service-name solarchain-api \
  --task-definition solarchain-backend:1 \
  --desired-count 2
```

### Environment Configuration (Staging)

```bash
ENVIRONMENT=staging
SERVER_HOST=0.0.0.0
SERVER_PORT=8000

# Database - RDS
DATABASE_URL=postgresql://user:pass@rds-staging.amazonaws.com:5432/solarchain
DATABASE_POOL_SIZE=30

# Redis - ElastiCache
REDIS_URL=redis://redis-staging.amazonaws.com:6379

# Stellar Testnet
STELLAR_NETWORK=testnet
STELLAR_HORIZON_URL=https://horizon-testnet.stellar.org

# Security
JWT_SECRET=$(aws secretsmanager get-secret-value --secret-id jwt-secret | jq -r .SecretString)
CORS_ORIGINS=https://staging.solarchain.dev

# Monitoring
LOG_LEVEL=info
ENABLE_METRICS=true
```

## Production Deployment

### Kubernetes Deployment (Recommended)

#### Prerequisites
- Kubernetes cluster (EKS, GKE, AKS)
- Helm package manager
- Kubectl configured

#### Helm Chart

```yaml
# helm/values.yaml
image:
  repository: registry.example.com/solarchain-backend
  tag: 1.0.0
  pullPolicy: IfNotPresent

replicas: 3

resources:
  requests:
    memory: "512Mi"
    cpu: "500m"
  limits:
    memory: "1Gi"
    cpu: "1000m"

env:
  ENVIRONMENT: production
  STELLAR_NETWORK: public
  DATABASE_POOL_SIZE: 50
  ENABLE_METRICS: "true"

secrets:
  - JWT_SECRET
  - DATABASE_URL
  - REDIS_URL

ingress:
  enabled: true
  className: nginx
  hosts:
    - host: api.solarchain.dev
      paths:
        - path: /
          pathType: Prefix
  tls:
    - secretName: solarchain-tls
      hosts:
        - api.solarchain.dev
```

#### Deploy with Helm

```bash
# Add Helm repository
helm repo add renewio https://charts.renewio.dev
helm repo update

# Install release
helm install solarchain-backend renewio/solarchain-backend \
  --namespace production \
  --values helm/values-prod.yaml

# Verify deployment
kubectl rollout status deployment/solarchain-backend -n production

# Check logs
kubectl logs -f deployment/solarchain-backend -n production
```

### Environment Configuration (Production)

```bash
ENVIRONMENT=production

# Server
SERVER_HOST=0.0.0.0
SERVER_PORT=8000
SERVER_WORKERS=8

# Database - Multi-region
DATABASE_URL=postgresql://solarchain:SECRET@prod-db.region1.amazonaws.com/solarchain
DATABASE_POOL_SIZE=50
DATABASE_MIN_IDLE=20

# Redis - Cluster
REDIS_URL=redis-cluster://redis-prod-node1:6379,redis-prod-node2:6379
REDIS_CLUSTER_ENABLED=true

# Stellar Public Network
STELLAR_NETWORK=public
STELLAR_HORIZON_URL=https://horizon.stellar.org

# Soroban RPC
SOROBAN_RPC_URL=https://mainnet.usefathom.com:443/soroban/rpc/v1

# Security
JWT_SECRET=<secure-random-secret-from-vault>
CORS_ORIGINS=https://solarchain.dev,https://app.solarchain.dev
ENABLE_RATE_LIMITING=true
RATE_LIMIT_REQUESTS=1000
RATE_LIMIT_WINDOW_SECONDS=60

# Monitoring
LOG_LEVEL=info
LOG_FORMAT=json
ENABLE_METRICS=true
METRICS_PORT=9090
ENABLE_TRACING=true

# Backups
BACKUP_ENABLED=true
BACKUP_INTERVAL_HOURS=6
```

### Database Setup (Production)

```bash
# Create RDS instance
aws rds create-db-instance \
  --db-instance-identifier solarchain-prod \
  --db-instance-class db.t3.medium \
  --engine postgres \
  --master-username admin \
  --allocated-storage 100 \
  --backup-retention-period 30 \
  --multi-az

# Enable backups
aws rds modify-db-instance \
  --db-instance-identifier solarchain-prod \
  --backup-retention-period 30 \
  --enable-cloud watch-logs-exports postgresql

# Run migrations
sqlx migrate run
```

### Cache Setup (Production)

```bash
# Create ElastiCache Redis cluster
aws elasticache create-replication-group \
  --replication-group-description "SolarChain Production" \
  --engine redis \
  --engine-version 7.0 \
  --replication-group-id solarchain-prod \
  --cache-node-type cache.r6g.large \
  --num-cache-clusters 3 \
  --automatic-failover-enabled
```

## Health Checks & Monitoring

### Application Health

```bash
# Health endpoint (no auth required)
curl https://api.solarchain.dev/health
# Response: {"status": "healthy", "timestamp": "..."}

# Status endpoint (admin only)
curl -H "Authorization: Bearer <token>" \
  https://api.solarchain.dev/status
```

### Kubernetes Health Checks

```yaml
livenessProbe:
  httpGet:
    path: /health
    port: 8000
  initialDelaySeconds: 10
  periodSeconds: 30

readinessProbe:
  httpGet:
    path: /health
    port: 8000
  initialDelaySeconds: 5
  periodSeconds: 10
```

### Monitoring with Prometheus

```yaml
# prometheus-values.yaml
prometheus:
  scrapeInterval: 15s
  targets:
    - job_name: 'solarchain'
      static_configs:
        - targets: ['solarchain-backend:9090']
```

### Alerting Rules

```yaml
groups:
  - name: solarchain
    rules:
      - alert: HighErrorRate
        expr: rate(http_requests_total{status=~"5.."}[5m]) > 0.01
        for: 5m
        
      - alert: DatabaseDown
        expr: up{job="postgres"} == 0
        for: 1m
        
      - alert: RedisDown
        expr: up{job="redis"} == 0
        for: 1m
```

## Logging & Tracing

### Structured Logging

```json
{"timestamp":"2026-05-11T10:00:00Z","level":"INFO","message":"Contribution processed","campaign_id":"c123","amount_usdc":100,"tx_hash":"tx..."}
```

### Distributed Tracing

```bash
# Enable OpenTelemetry
export OTEL_EXPORTER_OTLP_ENDPOINT=https://uptake.example.com:4317
export OTEL_SERVICE_NAME=solarchain-backend
```

## Scaling

### Horizontal Scaling

```bash
# Auto-scaling policy (Kubernetes)
kubectl autoscale deployment solarchain-backend \
  --min=3 --max=10 \
  --cpu-percent=70
```

### Performance Tuning

```bash
# Database connection pool
DATABASE_POOL_SIZE=50    # For 3 instances = 150 total

# Worker threads
SERVER_WORKERS=8

# Cache settings
CACHE_TTL=3600
CACHE_ENABLED=true
```

## Backup & Disaster Recovery

### Database Backups

```bash
# Automated: AWS RDS with 30-day retention
# Manual backup
aws rds create-db-snapshot \
  --db-instance-identifier solarchain-prod \
  --db-snapshot-identifier solarchain-prod-backup-$(date +%Y%m%d)
```

### Restore from Backup

```bash
# Create new database from snapshot
aws rds restore-db-instance-from-db-snapshot \
  --db-instance-identifier solarchain-prod-restored \
  --db-snapshot-identifier solarchain-prod-backup-20260511
```

## Secrets Management

### Using AWS Secrets Manager

```bash
# Store secrets
aws secretsmanager create-secret \
  --name solarchain/prod/jwt-secret \
  --secret-string $(openssl rand -base64 32)

# Retrieve in application
let secret = aws_sdk_secretsmanager::get_secret_value(...).await?;
```

### Using Kubernetes Secrets

```bash
# Create secret
kubectl create secret generic solarchain-secrets \
  --from-literal=jwt-secret=$(openssl rand -base64 32) \
  -n production

# Reference in deployment
env:
  - name: JWT_SECRET
    valueFrom:
      secretKeyRef:
        name: solarchain-secrets
        key: jwt-secret
```

## SSL/TLS Configuration

```bash
# Let's Encrypt with cert-manager
kubectl apply -f https://github.com/cert-manager/cert-manager/releases/download/v1.12.0/cert-manager.yaml

# Certificate issuer
apiVersion: cert-manager.io/v1
kind: ClusterIssuer
metadata:
  name: letsencrypt
spec:
  acme:
    server: https://acme-v02.api.letsencrypt.org/directory
    email: admin@renewio.dev
    privateKeySecretRef:
      name: letsencrypt-key
    solvers:
      - http01:
          ingress:
            class: nginx
```

## Maintenance

### Update Deployment

```bash
# Build and push new version
docker build -t solarchain-backend:1.1.0 .
docker push registry.example.com/solarchain-backend:1.1.0

# Update Helm values
helm upgrade solarchain-backend renewio/solarchain-backend \
  --set image.tag=1.1.0

# Verify rollout
kubectl rollout status deployment/solarchain-backend -n production
```

### Rollback

```bash
# Rollback to previous version
helm rollback solarchain-backend

# Or manually
kubectl rollout undo deployment/solarchain-backend -n production
```

## Disaster Recovery Plan

### RTO/RPO Targets
- **RTO (Recovery Time Objective)**: 1 hour
- **RPO (Recovery Point Objective)**: 15 minutes

### Recovery Procedures

1. **Database Failure**: Restore from backup (< 15 min)
2. **Service Failure**: Automatic restart via Kubernetes
3. **Region Failure**: Failover to backup region (< 1 hour)

## Checklist

### Pre-Deployment
- [ ] All tests passing
- [ ] Security audit completed
- [ ] Load testing completed
- [ ] Monitoring configured
- [ ] Backups working
- [ ] Disaster recovery plan ready

### Post-Deployment
- [ ] Application healthy
- [ ] Database connected
- [ ] Cache working
- [ ] Blockchain connected
- [ ] Monitoring active
- [ ] Logs flowing

See [README.md](../README.md) for environment setup instructions.
