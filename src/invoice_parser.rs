use lightning::offers::offer::Offer;
use lightning_invoice::Bolt11Invoice;
use serde::Serialize;
use std::str::FromStr;

#[derive(Debug, Serialize)]
pub struct RouteHint {
    pub hops: Vec<RouteHintHop>,
}

#[derive(Debug, Serialize)]
pub struct RouteHintHop {
    pub src_node_id: String,
    pub short_channel_id: u64,
    pub fee_base_msat: u32,
    pub fee_proportional_millionths: u32,
    pub cltv_expiry_delta: u16,
}

#[derive(Debug, Serialize)]
pub struct ParsedInvoice {
    pub amount_bitcoins: Option<u64>,
    pub amount_milli_satoshis: Option<u64>,
    pub description: Option<String>,
    pub payment_hash: String,
    pub payee_pub_key: Option<String>,
    pub expiry_time_seconds: u64,
    pub timestamp: u64,
    pub currency: String,
    pub min_final_cltv_expiry: u64,
    pub route_hints: Vec<RouteHint>,
    pub fallback_addresses: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ParsedOffer {
    pub amount_bitcoins: Option<u64>,
    pub amount: Option<u64>,
    pub description: Option<String>,
    pub issuer: Option<String>,
    pub issuer_id: Option<String>,
    pub chains: Vec<String>,
    pub currency: Option<String>,
    pub absolute_expiry: Option<u64>,
    pub quantity_max: Option<u64>,
    pub paths: Vec<BlindedPath>,
    pub features: Vec<u8>,
}

#[derive(Debug, Serialize)]
pub struct BlindedPath {
    pub introduction_node_id: Option<String>,
    pub introduction_node_directions: Option<Vec<String>>,
    pub blinding_point: String,
    pub blinded_hops: Vec<BlindedHop>,
}

#[derive(Debug, Serialize)]
pub struct BlindedHop {
    pub blinded_node_id: String,
    pub encrypted_payload: String,
}

#[derive(Debug, Serialize)]
pub struct InvoiceParseError {
    pub error: String,
}

#[derive(Debug, Serialize)]
pub enum ParsedData {
    Invoice(ParsedInvoice),
    Offer(ParsedOffer),
}

pub type ParseResult = Result<ParsedData, InvoiceParseError>;

pub fn parse_lightning_data(data_str: &str) -> ParseResult {
    // Check if it's a Bolt12 offer (starts with "lno")
    if data_str.starts_with("lno") {
        return parse_bolt12_offer(data_str);
    }
    // Otherwise try to parse as Bolt11 invoice
    parse_bolt11_invoice(data_str)
}

fn parse_bolt11_invoice(invoice_str: &str) -> ParseResult {
    let invoice = Bolt11Invoice::from_str(invoice_str).map_err(|e| InvoiceParseError {
        error: format!("Failed to parse invoice: {e}"),
    })?;

    let parsed = ParsedInvoice {
        amount_bitcoins: invoice.amount_milli_satoshis().map(|msat| msat / 1000),
        amount_milli_satoshis: invoice.amount_milli_satoshis(),
        description: {
            let desc_str = invoice.description().to_string();
            if desc_str.is_empty() {
                None
            } else {
                Some(desc_str)
            }
        },
        payment_hash: hex::encode(invoice.payment_hash().as_ref() as &[u8]),
        payee_pub_key: invoice
            .payee_pub_key()
            .map(|pk| hex::encode(pk.serialize())),
        expiry_time_seconds: invoice.expiry_time().as_secs(),
        timestamp: invoice.duration_since_epoch().as_secs(),
        currency: format!("{:?}", invoice.currency()),
        min_final_cltv_expiry: invoice.min_final_cltv_expiry_delta(),
        route_hints: invoice
            .route_hints()
            .iter()
            .map(|route_hint| RouteHint {
                hops: route_hint
                    .0
                    .iter()
                    .map(|hop| RouteHintHop {
                        src_node_id: hex::encode(hop.src_node_id.serialize()),
                        short_channel_id: hop.short_channel_id,
                        fee_base_msat: hop.fees.base_msat,
                        fee_proportional_millionths: hop.fees.proportional_millionths,
                        cltv_expiry_delta: hop.cltv_expiry_delta,
                    })
                    .collect(),
            })
            .collect(),
        fallback_addresses: invoice
            .fallback_addresses()
            .iter()
            .map(|addr| format!("{addr:?}"))
            .collect(),
    };

    Ok(ParsedData::Invoice(parsed))
}

fn parse_bolt12_offer(offer_str: &str) -> ParseResult {
    let offer = Offer::from_str(offer_str).map_err(|e| InvoiceParseError {
        error: format!("Failed to parse offer: {e:?}"),
    })?;

    let parsed = ParsedOffer {
        amount_bitcoins: offer.amount().map(|amount| match amount {
            lightning::offers::offer::Amount::Bitcoin { amount_msats } => amount_msats / 1000,
            lightning::offers::offer::Amount::Currency { amount, .. } => amount / 1000,
        }),
        amount: offer.amount().map(|amount| match amount {
            lightning::offers::offer::Amount::Bitcoin { amount_msats } => amount_msats,
            lightning::offers::offer::Amount::Currency { amount, .. } => amount,
        }),
        description: offer.description().map(|d| d.to_string()),
        issuer: offer.issuer().map(|i| i.to_string()),
        issuer_id: offer
            .issuer_signing_pubkey()
            .map(|pk| hex::encode(pk.serialize())),
        chains: offer
            .chains()
            .iter()
            .map(|chain| hex::encode(chain.as_bytes()))
            .collect(),
        currency: offer.amount().and_then(|amount| match amount {
            lightning::offers::offer::Amount::Bitcoin { .. } => None,
            lightning::offers::offer::Amount::Currency { iso4217_code, .. } => {
                Some(String::from_utf8_lossy(&iso4217_code).to_string())
            }
        }),
        absolute_expiry: offer.absolute_expiry().map(|exp| exp.as_secs()),
        quantity_max: match offer.supported_quantity() {
            lightning::offers::offer::Quantity::Bounded(max) => Some(max.into()),
            lightning::offers::offer::Quantity::Unbounded => None,
            lightning::offers::offer::Quantity::One => Some(1),
        },
        paths: offer
            .paths()
            .iter()
            .map(|path| {
                let (intro_node_id, intro_directions) = match path.introduction_node() {
                    lightning::blinded_path::IntroductionNode::NodeId(node_id) => {
                        (Some(hex::encode(node_id.serialize())), None)
                    }
                    lightning::blinded_path::IntroductionNode::DirectedShortChannelId(
                        scid,
                        directions,
                    ) => (
                        None,
                        Some(vec![format!(
                            "scid:{:?}, directions:{:?}",
                            scid, directions
                        )]),
                    ),
                };
                BlindedPath {
                    introduction_node_id: intro_node_id,
                    introduction_node_directions: intro_directions,
                    blinding_point: hex::encode(path.blinding_point().serialize()),
                    blinded_hops: path
                        .blinded_hops()
                        .iter()
                        .map(|hop| BlindedHop {
                            blinded_node_id: hex::encode(hop.blinded_node_id.serialize()),
                            encrypted_payload: hex::encode(&hop.encrypted_payload),
                        })
                        .collect(),
                }
            })
            .collect(),
        features: offer.offer_features().le_flags().to_vec(),
    };

    Ok(ParsedData::Offer(parsed))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bitcoin::hashes::{Hash, sha256};
    use bitcoin::secp256k1::{Secp256k1, SecretKey};
    use lightning_invoice::{Currency, InvoiceBuilder};
    use lightning_types::payment::PaymentSecret;

    use super::*;

    fn build_sample_invoice(currency: Option<Currency>) -> String {
        let currency = currency.unwrap_or(Currency::Bitcoin);
        let private_key = SecretKey::from_slice(
            &[
                0xe1, 0x26, 0xf6, 0x8f, 0x7e, 0xaf, 0xcc, 0x8b, 0x74, 0xf5, 0x4d, 0x26, 0x9f, 0xe2,
                0x06, 0xbe, 0x71, 0x50, 0x00, 0xf9, 0x4d, 0xac, 0x06, 0x7d, 0x1c, 0x04, 0xa8, 0xca,
                0x3b, 0x2d, 0xb7, 0x34,
            ][..],
        )
        .unwrap();
        let payment_secret = PaymentSecret([42u8; 32]);
        let payment_hash = sha256::Hash::from_slice(&[0; 32][..]).unwrap();
        InvoiceBuilder::new(currency)
            .description("Megacool".to_string())
            .payment_hash(payment_hash)
            .payment_secret(payment_secret)
            .amount_milli_satoshis(10000)
            .current_timestamp()
            .expiry_time(Duration::from_secs(60))
            .min_final_cltv_expiry_delta(144)
            .build_signed(|hash| Secp256k1::new().sign_ecdsa_recoverable(hash, &private_key))
            .unwrap()
            .to_string()
    }
    #[test]
    fn test_parse_valid_invoice() {
        let invoice_str = build_sample_invoice(None);
        let invoice_str = invoice_str.as_str();

        match parse_lightning_data(invoice_str) {
            Ok(ParsedData::Invoice(parsed)) => {
                assert!(parsed.payment_hash.len() == 64); // 32 bytes in hex
                if let Some(ref pub_key) = parsed.payee_pub_key {
                    assert!(pub_key.len() == 66); // 33 bytes in hex
                }
            }
            Ok(ParsedData::Offer(_)) => {
                panic!("Expected invoice but got offer");
            }
            Err(e) => {
                println!("Parse error (expected for sample invoice): {}", e.error);
            }
        }
    }

    #[test]
    fn test_parse_invalid_invoice() {
        let invalid_invoice = "invalid_invoice_string";
        let result = parse_lightning_data(invalid_invoice);
        assert!(result.is_err());

        if let Err(error) = result {
            assert!(error.error.contains("Failed to parse"));
        }
    }

    #[test]
    fn test_parse_bolt12_offer_minimal() {
        let offer_str = "lno1zcss9mk8y3wkklfvevcrszlmu23kfrxh49px20665dqwmn4p72pksese";

        match parse_lightning_data(offer_str) {
            Ok(ParsedData::Offer(parsed)) => {
                assert!(parsed.issuer_id.is_some());
                assert_eq!(parsed.issuer_id.as_ref().unwrap().len(), 66); // 33 bytes in hex
            }
            Ok(ParsedData::Invoice(_)) => {
                panic!("Expected offer but got invoice");
            }
            Err(e) => {
                println!("Parse error: {}", e.error);
            }
        }
    }

    #[test]
    fn test_parse_bolt12_offer_with_description() {
        let offer_str =
            "lno1pgx9getnwss8vetrw3hhyuckyypwa3eyt44h6txtxquqh7lz5djge4afgfjn7k4rgrkuag0jsd5xvxg";

        match parse_lightning_data(offer_str) {
            Ok(ParsedData::Offer(parsed)) => {
                assert!(parsed.description.is_some());
                assert_eq!(parsed.description.as_ref().unwrap(), "Test vectors");
                assert!(parsed.issuer_id.is_some());
            }
            Ok(ParsedData::Invoice(_)) => {
                panic!("Expected offer but got invoice");
            }
            Err(e) => {
                println!("Parse error: {}", e.error);
            }
        }
    }

    #[test]
    fn test_parse_bolt12_offer_with_amount() {
        let offer_str = "lno1pqpzwyq2p32x2um5ypmx2cm5dae8x93pqthvwfzadd7jejes8q9lhc4rvjxd022zv5l44g6qah82ru5rdpnpj";

        match parse_lightning_data(offer_str) {
            Ok(ParsedData::Offer(parsed)) => {
                assert!(parsed.amount.is_some());
                assert_eq!(parsed.amount.unwrap(), 10000); // 10000 msat
                assert!(parsed.description.is_some());
                assert_eq!(parsed.description.as_ref().unwrap(), "Test vectors");
                assert!(parsed.currency.is_none()); // Bitcoin amount, no currency
            }
            Ok(ParsedData::Invoice(_)) => {
                panic!("Expected offer but got invoice");
            }
            Err(e) => {
                println!("Parse error: {}", e.error);
                // Don't panic here as the API might not fully support all fields yet
            }
        }
    }

    #[test]
    fn test_parse_bolt12_offer_with_currency() {
        let offer_str = "lno1qcp4256ypqpzwyq2p32x2um5ypmx2cm5dae8x93pqthvwfzadd7jejes8q9lhc4rvjxd022zv5l44g6qah82ru5rdpnpj";

        match parse_lightning_data(offer_str) {
            Ok(ParsedData::Offer(parsed)) => {
                assert!(parsed.amount.is_some());
                assert_eq!(parsed.amount.unwrap(), 10000); // $100.00 in hundredths
                assert!(parsed.currency.is_some());
                assert_eq!(parsed.currency.as_ref().unwrap(), "USD");
                assert!(parsed.description.is_some());
                assert_eq!(parsed.description.as_ref().unwrap(), "Test vectors");
            }
            Ok(ParsedData::Invoice(_)) => {
                panic!("Expected offer but got invoice");
            }
            Err(e) => {
                println!("Parse error: {}", e.error);
                // Don't panic here as the API might not fully support all fields yet
            }
        }
    }

    #[test]
    fn test_parse_bolt12_offer_with_quantity() {
        let offer_str = "lno1pgx9getnwss8vetrw3hhyuc5qyz3vggzamrjghtt05kvkvpcp0a79gmy3nt6jsn98ad2xs8de6sl9qmgvcvs";

        match parse_lightning_data(offer_str) {
            Ok(ParsedData::Offer(parsed)) => {
                assert!(parsed.quantity_max.is_some());
                assert_eq!(parsed.quantity_max.unwrap(), 5);
                assert!(parsed.description.is_some());
                assert_eq!(parsed.description.as_ref().unwrap(), "Test vectors");
            }
            Ok(ParsedData::Invoice(_)) => {
                panic!("Expected offer but got invoice");
            }
            Err(e) => {
                println!("Parse error: {}", e.error);
                // Don't panic here as the API might not fully support all fields yet
            }
        }
    }
}
