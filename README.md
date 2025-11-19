# Music Collaboration Smart Contract

## Overview

The Music Collaboration Smart Contract is a Soroban-based smart contract designed for the Stellar blockchain that enables musicians and artists to collaboratively manage music tracks and automatically distribute revenue based on predefined share percentages. This contract provides a transparent and trustless way to handle music royalties and revenue sharing among multiple collaborators.

## Features

- **Create Collaborations**: Set up new music collaborations with multiple artists
- **Revenue Tracking**: Record and track total revenue for each collaboration
- **Proportional Distribution**: Automatically calculate earnings based on share percentages
- **Withdrawal System**: Allow artists to withdraw their earned share
- **Transparency**: View collaboration and collaborator details at any time
- **Validation**: Built-in checks to ensure shares total 100% and prevent errors

## Data Structures

### Collaboration

Represents a music track collaboration.

```rust
pub struct Collaboration {
    pub collab_id: u64,           // Unique identifier for the collaboration
    pub track_name: String,       // Name of the track
    pub total_revenue: u64,       // Total revenue accumulated
    pub is_active: bool,          // Status of the collaboration
}
```

### Collaborator

Represents an artist's participation in a collaboration.

```rust
pub struct Collaborator {
    pub artist: Address,          // Stellar address of the artist
    pub collab_id: u64,           // Associated collaboration ID
    pub share_percentage: u64,    // Share in basis points (2500 = 25%)
    pub earnings_withdrawn: u64,  // Total amount already withdrawn
}
```

## Contract Functions

### 1. `create_collaboration`

Creates a new music collaboration with multiple artists and their respective share percentages.

**Parameters:**
- `env: Env` - Contract environment
- `track_name: String` - Name of the music track
- `artists: Vec<Address>` - List of artist addresses
- `share_percentages: Vec<u64>` - List of share percentages in basis points

**Returns:** `u64` - The unique collaboration ID

**Validations:**
- Artists and share percentages vectors must have the same length
- Total share percentages must equal 10000 (representing 100%)

**Example:**
```rust
// Creating a collaboration with 3 artists
// Artist 1: 50%, Artist 2: 30%, Artist 3: 20%
let collab_id = create_collaboration(
    env,
    String::from_str(&env, "Summer Hits"),
    vec![&env, artist1_address, artist2_address, artist3_address],
    vec![&env, 5000, 3000, 2000]
);
```

### 2. `add_revenue`

Adds revenue to an existing collaboration.

**Parameters:**
- `env: Env` - Contract environment
- `collab_id: u64` - The collaboration ID
- `revenue_amount: u64` - Amount of revenue to add

**Validations:**
- Collaboration must be active

**Example:**
```rust
// Adding 10000 units of revenue
add_revenue(env, collab_id, 10000);
```

### 3. `withdraw_earnings`

Allows an artist to withdraw their accumulated earnings from a collaboration.

**Parameters:**
- `env: Env` - Contract environment
- `artist: Address` - The artist's address
- `collab_id: u64` - The collaboration ID

**Returns:** `u64` - Amount withdrawn

**Validations:**
- Requires artist authentication
- Artist must be part of the collaboration
- Must have available earnings to withdraw

**Calculation:**
```
Total Earnings = (Total Revenue × Share Percentage) / 10000
Available Earnings = Total Earnings - Previously Withdrawn Amount
```

**Example:**
```rust
// Artist withdrawing their earnings
let amount = withdraw_earnings(env, artist_address, collab_id);
```

### 4. `view_collaboration`

Retrieves the details of a collaboration.

**Parameters:**
- `env: Env` - Contract environment
- `collab_id: u64` - The collaboration ID

**Returns:** `Collaboration` - Collaboration details

**Example:**
```rust
let collab = view_collaboration(env, collab_id);
```

### 5. `view_collaborator`

Retrieves the details of a specific artist in a collaboration.

**Parameters:**
- `env: Env` - Contract environment
- `artist: Address` - The artist's address
- `collab_id: u64` - The collaboration ID

**Returns:** `Collaborator` - Collaborator details

**Example:**
```rust
let collaborator = view_collaborator(env, artist_address, collab_id);
```

## Share Percentage System

The contract uses **basis points** for share percentages:
- 1 basis point = 0.01%
- 100 basis points = 1%
- 10000 basis points = 100%

**Examples:**
- 25% share = 2500 basis points
- 33.33% share = 3333 basis points
- 50% share = 5000 basis points

## Usage Workflow

### 1. Creating a Collaboration

```rust
// Three artists creating a collaboration
// Artist A: 50%, Artist B: 30%, Artist C: 20%
let artists = vec![&env, address_a, address_b, address_c];
let shares = vec![&env, 5000, 3000, 2000];

let collab_id = create_collaboration(
    env.clone(),
    String::from_str(&env, "Our Hit Song"),
    artists,
    shares
);
```

### 2. Adding Revenue

```rust
// Revenue comes in from streaming, sales, etc.
add_revenue(env.clone(), collab_id, 50000);
add_revenue(env.clone(), collab_id, 25000);
// Total revenue is now 75000
```

### 3. Withdrawing Earnings

```rust
// Artist A withdraws (50% of 75000 = 37500)
let earnings_a = withdraw_earnings(env.clone(), address_a, collab_id);

// Artist B withdraws (30% of 75000 = 22500)
let earnings_b = withdraw_earnings(env.clone(), address_b, collab_id);
```

### 4. Checking Status

```rust
// View collaboration details
let collab = view_collaboration(env.clone(), collab_id);

// View specific artist's details
let artist_info = view_collaborator(env.clone(), address_a, collab_id);
```

## Storage

The contract uses instance storage with the following keys:

- `CollabBook::Collab(collab_id)` - Stores collaboration data
- `ArtistBook::Artist(artist_address, collab_id)` - Stores collaborator data
- `COLLAB_COUNTER` - Tracks the next collaboration ID

**TTL (Time To Live):** Storage entries are extended with a TTL of 5000 ledgers to ensure data persistence.

## Error Handling

The contract includes comprehensive error handling with panic messages for:

- **Length Mismatch**: Artists and share percentages vectors have different lengths
- **Invalid Total Share**: Share percentages don't sum to 10000 (100%)
- **Inactive Collaboration**: Attempting to add revenue to an inactive collaboration
- **Unauthorized Artist**: Artist not part of the specified collaboration
- **No Earnings Available**: No funds available for withdrawal

## Security Features

1. **Authentication Required**: `withdraw_earnings` requires artist authentication using `require_auth()`
2. **Share Validation**: Ensures total shares equal exactly 100%
3. **Active Status Check**: Revenue can only be added to active collaborations
4. **Participant Verification**: Artists can only withdraw from collaborations they're part of

## Testing Considerations

When testing this contract, consider:

1. Creating collaborations with various share distributions
2. Testing edge cases (equal shares, unequal shares)
3. Multiple revenue additions before withdrawal
4. Sequential withdrawals by different artists
5. Attempting unauthorized withdrawals
6. Verifying calculation accuracy with different revenue amounts

## Deployment

- Contract Address: CBPQB2C5IQ736XFO7QR6ONXYDZ4ABE6ZUZTI4VTMKSHJGVA3AT3C34O2
![alt text](image.png)
## License

This contract is provided as-is for demonstration purposes. Ensure proper auditing before production use.

## Future Enhancements

Potential improvements for future versions:

- Add ability to update share percentages
- Implement dispute resolution mechanism
- Add token integration for automatic payments
- Create collaboration deactivation function
- Add time-based revenue distribution
- Support for multiple payment tokens
- Implement streaming payment schedules

## Support

For issues, questions, or contributions, please refer to the project repository or contact the development team.