# Smart Contracts & Blockchain Integration

## Overview

SolarChain uses Stellar blockchain and Soroban smart contracts to enable transparent, on-chain campaign funding and milestone tracking.

## Architecture

```
┌────────────────────────────────────────────────┐
│         SolarChain Backend (Rust)              │
│                                                │
│  BlockchainService                            │
│  ├─ StellarClient                             │
│  └─ SorobanClient                             │
└────────────────────┬───────────────────────────┘
                     │
                     ↓
         ┌──────────────────────┐
         │  Stellar Horizon API │
         │  (Transaction mgmt)  │
         └──────────┬───────────┘
                    │
         ┌──────────────────────┐
         │  Soroban RPC Server  │
         │  (Smart Contracts)   │
         └──────────┬───────────┘
                    │
         ┌──────────────────────┐
         │ Stellar Validators   │
         │ (Network consensus)  │
         └──────────────────────┘
```

## Smart Contracts

### 1. Campaign Funding Contract

**Purpose**: Manage campaign funding pools and track contributions

**Responsibilities**:
- Accept USDC contributions
- Record contributor information
- Validate contribution amounts
- Track campaign funding progress

**Key Functions**:

```rust
// Initialize campaign on-chain
pub fn init_campaign(
    campaign_id: String,
    creator: Address,
    funding_goal: i128,
    deadline: u64,
) -> Result<(), Error>

// Record a contribution
pub fn contribute(
    campaign_id: String,
    contributor: Address,
    amount: i128,
) -> Result<(), Error>

// Get campaign details
pub fn get_campaign(campaign_id: String) -> Result<Campaign, Error>

// Get total raised for campaign
pub fn get_total_raised(campaign_id: String) -> Result<i128, Error>
```

### 2. Milestone Release Contract

**Purpose**: Hold and conditionally release campaign funds based on milestones

**Responsibilities**:
- Hold funds in escrow until milestone completion
- Release funds when milestones are approved
- Validate milestone approvals
- Return funds if campaign fails

**Key Functions**:

```rust
// Create a milestone for a campaign
pub fn create_milestone(
    campaign_id: String,
    milestone_id: String,
    title: String,
    target_amount: i128,
) -> Result<(), Error>

// Approve milestone completion
pub fn approve_milestone(
    campaign_id: String,
    milestone_id: String,
    approver: Address,
) -> Result<(), Error>

// Release funds for completed milestone
pub fn release_funds(
    campaign_id: String,
    milestone_id: String,
) -> Result<(), Error>

// Get milestone status
pub fn get_milestone(
    campaign_id: String,
    milestone_id: String,
) -> Result<Milestone, Error>
```

### 3. Reward Contract (Future)

**Purpose**: Issue NFTs and track contributor achievements

**Proposed Features**:
- Issue NFT certificates to contributors
- Track achievement badges
- Calculate sustainability points
- Leaderboard management

## Integration Points

### Authentication & Wallets

The backend integrates with Stellar-compatible wallets:

```rust
pub async fn verify_wallet_signature(
    address: &str,
    challenge: &str,
    signature: &str,
) -> Result<bool, BlockchainError> {
    // Verify signature matches address
    // Validate challenge hasn't expired
    // Issue JWT on success
}
```

### Transaction Processing

```rust
pub async fn process_contribution(
    campaign_id: &str,
    contributor_address: &str,
    amount_usdc: Decimal,
) -> Result<String, BlockchainError> {
    // 1. Build USDC transfer transaction
    let transaction = build_usdc_transfer_tx(
        contributor_address,
        campaign_wallet(),
        amount_usdc,
    )?;
    
    // 2. Record transaction on-chain via Soroban
    submit_contribution_to_contract(
        campaign_id,
        contributor_address,
        amount_usdc,
    ).await?;
    
    // 3. Return transaction hash
    Ok(transaction.hash())
}
```

### Stellar Account Setup

```rust
pub async fn setup_campaign_account(
    campaign_id: &str,
) -> Result<String, BlockchainError> {
    // Create Stellar account for campaign
    let keypair = random();
    let account = create_account(&keypair).await?;
    
    // Fund with initial XLM for operations
    fund_account(&account.address(), 10).await?;
    
    // Set up trustline for USDC
    establish_usdc_trustline(&account).await?;
    
    Ok(account.address())
}
```

## Network Configuration

### Testnet (Development)
```
Network ID: T
Horizon URL: https://horizon-testnet.stellar.org
Soroban RPC: https://soroban-testnet.stellar.org
USDC Issuer: GBBD47UZQ2BNSE2OKSJVG2ZCBNVVSS4VB5H3DCMH3TPWGC4TI5V3DKFZ
USDC Code: USDC
```

### Production (Public)
```
Network ID: Public Global Stellar
Horizon URL: https://horizon.stellar.org
Soroban RPC: https://mainnet.usefathom.com:443/soroban/rpc/v1
USDC Issuer: [Production Issuer]
USDC Code: USDC
```

## Stellar Transaction Flow

### Contribution Transaction Structure

```
     TransactionBuilder
           ↓
    ├─ Source Account: Campaign Wallet
    ├─ Base Fee: 100 stroops
    ├─ Timeout: 300 seconds
    │
    ├─ Operation 1: PAYMENT
    │   ├─ From: Contributor
    │   ├─ To: Campaign Wallet
    │   ├─ Asset: USDC
    │   └─ Amount: Contribution Amount
    │
    ├─ Operation 2: Soroban Invoke
    │   ├─ Contract: FundingPool Contract
    │   ├─ Function: contribute
    │   └─ Args:
    │       ├─ campaign_id
    │       ├─ contributor
    │       └─ amount
    │
    └─ Signatures: [Contributor, Campaign]
```

### Transaction Lifecycle

```
1. Create Transaction
   └─ Build with Source Account

2. Sign Transaction
   └─ Contributor signs with private key

3. Submit to Network
   └─ POST to Horizon /transactions endpoint

4. Network Processing (3-5 seconds typical)
   ├─ Validators check signatures
   ├─ Execute operations
   └─ Add to ledger

5. Confirmation
   └─ Monitor tx status via polling

6. Result Callback
   └─ Update database with tx hash
```

## Error Handling

```rust
pub enum BlockchainError {
    // Network errors
    NetworkError(String),
    
    // Account errors
    AccountNotFound,
    InsufficientFunds,
    
    // Transaction errors
    InvalidTransaction,
    TransactionFailed(String),
    InvalidSignature,
    
    // Contract errors
    ContractError(String),
    
    // Validation errors
    InvalidAmount,
    InvalidAddress,
    CampaignNotFound,
}
```

## Monitoring & Observability

### Transaction Monitoring

```rust
pub async fn monitor_transaction(tx_hash: &str) {
    loop {
        match get_transaction_status(tx_hash).await {
            TransactionStatus::Confirmed => {
                info!("Transaction confirmed: {}", tx_hash);
                update_contribution_status("confirmed").await;
                break;
            }
            TransactionStatus::Failed => {
                error!("Transaction failed: {}", tx_hash);
                update_contribution_status("failed").await;
                break;
            }
            TransactionStatus::Pending => {
                // Still processing
                sleep(Duration::from_secs(2)).await;
            }
        }
    }
}
```

### Metrics

- Transaction success rate (target: 99%)
- Average transaction time (target: <5 seconds)
- Failed transactions by error type
- Contribution volume per hour

## Security Considerations

### Transaction Verification
- All transactions signed client-side (private key never leaves wallet)
- Verify signatures before processing
- Validate checksum on Stellar addresses
- Confirm transaction amounts match database records

### Account Security
- Campaign wallets managed securely
- Initial funding from secure treasury
- Monitor for unusual activity
- Rate limiting on operations

### Smart Contract Security
- Contracts audited before mainnet deployment
- No known vulnerabilities (reentrancy, overflow, etc.)
- Contract code is immutable once deployed
- Testing on testnet before production

## Deployment Checklist

- [ ] Contract code audited
- [ ] Testnet deployment successful
- [ ] Integration tests passing
- [ ] Load testing completed
- [ ] Monitoring configured
- [ ] Rollback plan ready
- [ ] Production deployment approved

## API Integration

### Stellar SDK Usage

```rust
use stellar_rust_sdk::*;

// Initialize client
let client = StellarClient::new(
    "https://horizon-testnet.stellar.org",
    Network::TestnetCustomConfig(),
);

// Get account details
let account = client.accounts().account_id("G...").execute().await?;

// Build transaction
let transaction = TransactionBuilder::new(
    &account,
    &Network::testnet(),
)
.add_operation(operation)
.set_timeout(300)
.build()?;

// Sign transaction
transaction.sign_with(&keypair)?;

// Submit to network
let response = client
    .transactions()
    .submit_transaction(&transaction)
    .execute()
    .await?;
```

### Soroban Integration

```rust
// Invoke smart contract function
let result = soroban_client.invoke_contract(
    &contract_address,
    &function_name,
    &[
        &campaign_id,
        &contributor_address,
        &amount,
    ],
).await?;
```

## Testing Strategy

### Unit Tests
- Address validation
- Amount validation
- Transaction building

### Integration Tests
- End-to-end contribution flow
- Testnet deployment
- Milestone release mechanics

### Load Tests
- Multiple concurrent transactions
- High-volume contribution scenarios

```bash
# Run blockchain tests
cargo test blockchain::tests

# Run integration tests
cargo test --test blockchain_integration
```

## Troubleshooting

### Common Issues

1. **Insufficient funds**: Ensure campaign wallet has enough XLM for operations
2. **Invalid signature**: Check wallet compatibility and network selection
3. **Transaction timeout**: Increase timeout or check network congestion
4. **Contract execution failed**: Validate contract state and parameters

### Debug Logging

```
RUST_LOG=debug cargo run
# Watch for blockchain-related logs
```

See [DEPLOYMENT.md](DEPLOYMENT.md) for production blockchain configuration.
