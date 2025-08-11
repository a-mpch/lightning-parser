use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use trust_dns_resolver::TokioAsyncResolver;
use trust_dns_resolver::config::*;

#[derive(Debug, Serialize)]
pub struct Bip353ParseError {
    pub error: String,
}

#[derive(Debug, Clone)]
pub struct ParsedBip353Address {
    pub username: String,
    pub domain: String,
    #[allow(dead_code)]
    pub original: String,
}

pub fn is_bip353_address(input: &str) -> bool {
    let email_regex = Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();
    let bitcoin_email_regex =
        Regex::new(r"^₿[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();

    email_regex.is_match(input) || bitcoin_email_regex.is_match(input)
}

pub fn parse_bip353_address(input: &str) -> Result<ParsedBip353Address, Bip353ParseError> {
    if !is_bip353_address(input) {
        return Err(Bip353ParseError {
            error: "Invalid BIP353 address format".to_string(),
        });
    }

    let address = if let Some(stripped) = input.strip_prefix('₿') {
        stripped // Skip the ₿ symbol (3 bytes in UTF-8)
    } else {
        input
    };

    let parts: Vec<&str> = address.split('@').collect();
    if parts.len() != 2 {
        return Err(Bip353ParseError {
            error: "Address must contain exactly one @ symbol".to_string(),
        });
    }

    Ok(ParsedBip353Address {
        username: parts[0].to_string(),
        domain: parts[1].to_string(),
        original: input.to_string(),
    })
}

#[mockall::automock]
pub trait DnsResolver {
    fn resolve_txt(
        &self,
        hostname: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, String>> + Send>>;
}

pub struct TrustDnsResolver {
    resolver: TokioAsyncResolver,
}

impl TrustDnsResolver {
    pub fn new() -> Result<Self, String> {
        let resolver =
            TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default());
        Ok(Self { resolver })
    }
}

impl DnsResolver for TrustDnsResolver {
    fn resolve_txt(
        &self,
        hostname: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, String>> + Send>> {
        let resolver = self.resolver.clone();
        let hostname = hostname.to_string();
        Box::pin(async move {
            let response = resolver
                .txt_lookup(&hostname)
                .await
                .map_err(|e| format!("DNS lookup failed: {e}"))?;

            let mut records = Vec::new();
            for record in response.iter() {
                let txt_data: String = record
                    .txt_data()
                    .iter()
                    .map(|data| String::from_utf8_lossy(data))
                    .collect::<Vec<_>>()
                    .join("");
                records.push(txt_data);
            }

            Ok(records)
        })
    }
}

pub async fn resolve_bip353_address<T: DnsResolver>(
    address: &ParsedBip353Address,
    resolver: &T,
) -> Result<String, Bip353ParseError> {
    let hostname = format!(
        "{}.user._bitcoin-payment.{}",
        address.username, address.domain
    );

    let txt_records = resolver
        .resolve_txt(&hostname)
        .await
        .map_err(|e| Bip353ParseError {
            error: format!("Failed to resolve DNS: {e}"),
        })?;

    let mut lno_offers = Vec::new();
    let mut other_bitcoin_records = Vec::new();

    for record in txt_records {
        if let Some(offer) = extract_lno_offer(&record) {
            lno_offers.push(offer);
        } else if contains_bitcoin_address(&record) {
            other_bitcoin_records.push(record);
        }
    }

    if !lno_offers.is_empty() {
        return Ok(lno_offers[0].clone());
    }

    if !other_bitcoin_records.is_empty() {
        return Err(Bip353ParseError {
            error: "Bitcoin address found but no Lightning offer available".to_string(),
        });
    }

    Err(Bip353ParseError {
        error: "No Lightning invoice or offer found".to_string(),
    })
}

fn extract_lno_offer(txt_record: &str) -> Option<String> {
    // Handle bitcoin: URI format: bitcoin:?lno=lno1...
    if txt_record.starts_with("bitcoin:") {
        if let Some(query_start) = txt_record.find('?') {
            let query_part = &txt_record[query_start + 1..];
            let params: std::collections::HashMap<String, String> = query_part
                .split('&')
                .filter_map(|param| {
                    let mut parts = param.splitn(2, '=');
                    let key = parts.next()?.to_string();
                    let value = parts.next()?.to_string();
                    Some((key, value))
                })
                .collect();

            if let Some(lno_value) = params.get("lno") {
                if lno_value.starts_with("lno") {
                    return Some(lno_value.clone());
                }
            }
        }
    }

    None
}

fn contains_bitcoin_address(txt_record: &str) -> bool {
    // Check for bitcoin: URI format
    if txt_record.starts_with("bitcoin:") {
        return true;
    }

    let key_value_pairs = parse_txt_record(txt_record);

    // Check for common Bitcoin-related keys
    key_value_pairs.contains_key("bitcoin")
        || key_value_pairs.contains_key("btc")
        || key_value_pairs.iter().any(|(_, v)| {
            // Check if value looks like a Bitcoin address (simplified check)
            v.len() >= 26
                && v.len() <= 35
                && (v.starts_with('1') || v.starts_with('3') || v.starts_with("bc1"))
        })
}

fn parse_txt_record(record: &str) -> HashMap<String, String> {
    let mut pairs = HashMap::new();

    for part in record.split_whitespace() {
        if let Some(eq_pos) = part.find('=') {
            let key = part[..eq_pos].to_lowercase();
            let value = part[eq_pos + 1..].to_string();
            pairs.insert(key, value);
        }
    }

    pairs
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockall::predicate::*;

    #[test]
    fn test_is_bip353_address() {
        assert!(is_bip353_address("matt@mattcorallo.com"));
        assert!(is_bip353_address("user@example.org"));
        assert!(is_bip353_address("₿satoshi@bitcoin.org"));

        assert!(!is_bip353_address("not-an-email"));
        assert!(!is_bip353_address("@example.com"));
        assert!(!is_bip353_address("user@"));
        assert!(!is_bip353_address("lnbc1..."));
    }

    #[test]
    fn test_parse_bip353_address() {
        let addr = parse_bip353_address("matt@mattcorallo.com").unwrap();
        assert_eq!(addr.username, "matt");
        assert_eq!(addr.domain, "mattcorallo.com");
        assert_eq!(addr.original, "matt@mattcorallo.com");

        let bitcoin_addr = parse_bip353_address("₿satoshi@bitcoin.org").unwrap();
        assert_eq!(bitcoin_addr.username, "satoshi");
        assert_eq!(bitcoin_addr.domain, "bitcoin.org");
        assert_eq!(bitcoin_addr.original, "₿satoshi@bitcoin.org");

        let result = parse_bip353_address("invalid");
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_lno_offer() {
        // Old lno= format should NOT be supported
        let old_format = "lno=bG5vMXBneGczZXRud3M4dmV0cncz";
        let no_offer = extract_lno_offer(old_format);
        assert!(no_offer.is_none());
        
        let invalid_record = "bitcoin=1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
        let no_offer2 = extract_lno_offer(invalid_record);
    assert!(no_offer2.is_none());
    
    // Only bitcoin: URI format should be supported
    let bitcoin_uri = "bitcoin:?lno=lno1zrxq8pjw7qjlm68mtp7e3yvxee4y5xrgjhhyf2fxhlphpckrvevh50u0qtx73q79y9dt5ug5d7tk7qs90klazggchdtppd90cae522cu3rpj7qszg0mtgk7qhrrvm2pvqnhtl25nd7gl38gnc4n9re0v2y4kkumtl4esqve77ean3258rvhlywwte0eyhm4qzy2833r7xdcz67r4nv4pm4ghsheg6j37wscjrwc8eufxf2";
    let bitcoin_offer = extract_lno_offer(bitcoin_uri);
    assert!(bitcoin_offer.is_some());
        assert!(bitcoin_offer.unwrap().starts_with("lno1"));
    }

    #[test]
    fn test_contains_bitcoin_address() {
        assert!(contains_bitcoin_address(
            "bitcoin=1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"
        ));
        assert!(contains_bitcoin_address(
            "btc=bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh"
        ));
        assert!(contains_bitcoin_address(
            "address=3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy"
        ));

        assert!(contains_bitcoin_address(
            "bitcoin:?lno=lno1..."
        ));
        assert!(!contains_bitcoin_address("email=test@example.com"));
    }

    #[tokio::test]
    async fn test_resolve_bip353_address_with_lno() {
        let mut mock_resolver = MockDnsResolver::new();

        mock_resolver
            .expect_resolve_txt()
            .with(eq("matt.user._bitcoin-payment.mattcorallo.com"))
            .times(1)
            .returning(|_| {
                Box::pin(async { Ok(vec!["bitcoin:?lno=lno1zrxq8pjw7qjlm68mtp7e3yvxee4y5xrgjhhyf2fxhlphpckrvevh50u0qtx73q79y9dt5ug5d7tk7qs90klazggchdtppd90cae522cu3rpj7qszg0mtgk7qhrrvm2pvqnhtl25nd7gl38gnc4n9re0v2y4kkumtl4esqve77ean3258rvhlywwte0eyhm4qzy2833r7xdcz67r4nv4pm4ghsheg6j37wscjrwc8eufxf2".to_string()]) })
            });

        let address = ParsedBip353Address {
            username: "matt".to_string(),
            domain: "mattcorallo.com".to_string(),
            original: "matt@mattcorallo.com".to_string(),
        };

        let result = resolve_bip353_address(&address, &mock_resolver).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_resolve_bip353_address_with_bitcoin_only() {
        let mut mock_resolver = MockDnsResolver::new();

        mock_resolver
            .expect_resolve_txt()
            .with(eq("user.user._bitcoin-payment.example.com"))
            .times(1)
            .returning(|_| {
                Box::pin(async {
                    Ok(vec![
                        "bitcoin=1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".to_string(),
                    ])
                })
            });

        let address = ParsedBip353Address {
            username: "user".to_string(),
            domain: "example.com".to_string(),
            original: "user@example.com".to_string(),
        };

        let result = resolve_bip353_address(&address, &mock_resolver).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().error.contains("no Lightning offer"));
    }

    #[tokio::test]
    async fn test_resolve_bip353_address_no_records() {
        let mut mock_resolver = MockDnsResolver::new();

        mock_resolver
            .expect_resolve_txt()
            .with(eq("missing.user._bitcoin-payment.example.com"))
            .times(1)
            .returning(|_| Box::pin(async { Ok(vec![]) }));

        let address = ParsedBip353Address {
            username: "missing".to_string(),
            domain: "example.com".to_string(),
            original: "missing@example.com".to_string(),
        };

        let result = resolve_bip353_address(&address, &mock_resolver).await;
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .error
                .contains("No Lightning invoice or offer found")
        );
    }
}
