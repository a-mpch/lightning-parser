# Lightning Parser - Agent Instructions

## Project Overview

Lightning-parser is a web service for decoding Lightning Network Bolt11 invoices and (future) Bolt12 offers. It's similar to <https://lightningdecoder.com/> and <https://lndecode.com/> but built in Rust.

## Technology Stack

- **Language**: Rust
- **Web Framework**: Rocket (v0.5.1)
- **Lightning Library**: lightning-invoice from rust-lightning (<https://github.com/lightningdevkit/rust-lightning>)
- **Templating**: Askama (planned for future UI)
- **Serialization**: Serde with JSON support

## Build & Test Commands

```bash
# Build the project
cargo build

# Run tests
cargo test

# Check for compilation errors
cargo check
```

## Server Management

**IMPORTANT**:

- The server runs on `localhost:8000`
- **DO NOT try to kill the server process automatically**
- **ALWAYS ask the user to restart the server** if needed
- Use `nohup cargo run > server.log 2>&1 & echo $! > server.pid` for background runs (if user permits)

## Dependencies

Key crates in Cargo.toml:

```toml
[dependencies]
rocket = { version = "0.5.1", features = ["json"] }
lightning-invoice = "0.33.2"
serde = { version = "1.0.219", features = ["derive"] }
serde_json = "1.0"
hex = "0.4"
```

## API Endpoints

### GET /q/<invoice_or_offer>

Parses a Lightning Network Bolt11 invoice (starts with `ln`) or Bolt12 offer (starts with `lno`) and returns JSON.

**Example Request:**

```
GET /q/lnbc1p5fy72edqqpp5qzwh2qquqx5hdrmcgkfdhqc8lnfndemljeex2f4z5t74rt7227dscqpcsp5uh4gd2hxvxx3k77qmrxtc8n7a2fa8um2ax8l8zzt9e986j4yw9vq9qyysgqxqyz5vqnp4qgzwmlw3uqxjy46my4ugkv8n9hg7ehmz6x6sst2d5qa9lmny7cmusrzjqv22wafr68wtchd4vzq7mj7zf2uzpv67xsaxcemfzak7wp7p0r29wzz36gqqseqqqcqqqqqqqqqqhwqqfqrhg5hyz9hylc7upfcd8ks249ds04sx5770xqm5437gmaaetf2pu5z4wd82mhkt84wg3pv60mmdz6n3rwynkhc7u8uut8mwu6hrxk23gqvrsepu
```

**Success Response (Bolt11 Invoice):**

```json
{
  "Invoice": {
    "amount_milli_satoshis": null,
    "description": null,
    "payment_hash": "009d75001c01a9768f784592db8307fcd336e77f96726526a2a2fd51afca579b",
    "payee_pub_key": "0204edfdd1e00d22575b25788b30f32dd1ecdf62d1b5082d4da03a5fee64f637c8",
    "expiry_time_seconds": 86400,
    "timestamp": 1754429785,
    "currency": "Bitcoin",
    "min_final_cltv_expiry": 24,
    "route_hints": [
      {
        "hops": [
          {
            "src_node_id": "0314a77523d1dcbc5db56081edcbc24ab820b35e343a6c6769176de707c178d457",
            "short_channel_id": 599491122999590918,
            "fee_base_msat": 0,
            "fee_proportional_millionths": 3000,
            "cltv_expiry_delta": 72
          }
        ]
      }
    ],
    "fallback_addresses": []
  }
}
```

**Success Response (Bolt12 Offer):**

```json
{
  "Offer": {
    "amount": 10000,
    "description": "Test vectors",
    "issuer": null,
    "issuer_id": "02eec7245d6b7d2ccb30380bfbe2a3648cd7a942653f5aa340edcea1f283686619",
    "chains": ["6fe28c0ab6f1b372c1a6a246ae63f74f931e8365e15a089c68d6190000000000"],
    "currency": null,
    "absolute_expiry": null,
    "quantity_max": null,
    "paths": [],
    "features": []
  }
}
```

**Error Response:**

```json
{
  "error": "Failed to parse invoice: Invalid bech32: parse failed: character error: invalid character (code=i)"
}
```

### GET /

Simple "Hello, world!" endpoint for health check.

## Code Structure

```
src/
├── main.rs              # Rocket server setup and route handlers
└── invoice_parser.rs    # Lightning invoice parsing logic
```

### Key Components

- **ParsedInvoice**: Main struct for serialized invoice data
- **RouteHint/RouteHintHop**: Structs for Lightning routing information
- **InvoiceParseError**: Error handling struct
- **parse_lightning_invoice()**: Core parsing function

## Testing

### Valid Test Invoice

```
lnbc1p5fy72edqqpp5qzwh2qquqx5hdrmcgkfdhqc8lnfndemljeex2f4z5t74rt7227dscqpcsp5uh4gd2hxvxx3k77qmrxtc8n7a2fa8um2ax8l8zzt9e986j4yw9vq9qyysgqxqyz5vqnp4qgzwmlw3uqxjy46my4ugkv8n9hg7ehmz6x6sst2d5qa9lmny7cmusrzjqv22wafr68wtchd4vzq7mj7zf2uzpv67xsaxcemfzak7wp7p0r29wzz36gqqseqqqcqqqqqqqqqqhwqqfqrhg5hyz9hylc7upfcd8ks249ds04sx5770xqm5437gmaaetf2pu5z4wd82mhkt84wg3pv60mmdz6n3rwynkhc7u8uut8mwu6hrxk23gqvrsepu
```

### Test Commands

```bash
# Test with valid invoice
curl -s "http://localhost:8000/q/[invoice]" | jq .

# Test with invalid invoice
curl -s "http://localhost:8000/q/invalid" | jq .
```

## Current Status

✅ **Completed Features:**

- Bolt11 invoice parsing via `/q/<invoice>` endpoint
- Bolt12 offer parsing via `/q/<offer>` endpoint
- JSON response with all invoice/offer fields
- Proper route hint parsing with hop details
- Clean description handling (string or null)
- Error handling for invalid invoices/offers
- Unit tests with official BOLT12 test vectors

🔄 **Future Plans:**

- Web UI with Askama templates
- Input forms for user-friendly invoice/offer entry
- Enhanced Bolt12 features (quantity, currency handling)

## Notes

- Server logs are written to `server.log`
- URL encoding in invoices is handled automatically by Rocket
- Route hints show actual Lightning Network routing data
- Description field returns `null` for empty descriptions
- All hex fields (payment_hash, node IDs) are properly encoded
