use lightning_parser::build_rocket;
use rocket::http::Status;
use rocket::local::asynchronous::Client;
use std::time::Duration;

use bitcoin::hashes::{Hash, sha256};
use bitcoin::secp256k1::{Secp256k1, SecretKey};
use lightning_invoice::{Currency, InvoiceBuilder};
use lightning_types::payment::PaymentSecret;

async fn test_client() -> Client {
    let rocket = build_rocket();
    Client::tracked(rocket)
        .await
        .expect("valid rocket instance")
}

/// Extract table data from HTML response for testing
fn extract_table_data(html: &str, field_name: &str) -> Option<String> {
    // Look for table rows with the field name
    let pattern = format!(r#"<td>{}</td>"#, field_name);
    if let Some(start) = html.find(&pattern) {
        // Find the next <td> which should contain the value
        let after_field = &html[start + pattern.len()..];
        if let Some(td_start) = after_field.find("<td>") {
            let value_start = td_start + 4; // length of "<td>"
            if let Some(td_end) = after_field[value_start..].find("</td>") {
                let value = &after_field[value_start..value_start + td_end];
                return Some(value.trim().to_string());
            }
        }
    }
    None
}

/// Check if HTML contains a specific table type
fn has_invoice_table(html: &str) -> bool {
    html.contains("Lightning Invoice (Bolt11)") && html.contains("class=\"invoice-table\"")
}

fn has_offer_table(html: &str) -> bool {
    html.contains("Lightning Offer (Bolt12)") && html.contains("class=\"offer-table\"")
}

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

#[rocket::async_test]
async fn integration_bolt11_invoice_yaml_with_agent() {
    let client = test_client().await;

    let currencies = [
        Currency::Bitcoin,
        Currency::BitcoinTestnet,
        Currency::Regtest,
        Currency::Simnet,
        Currency::Signet,
    ];
    for currency in currencies {
        let invoice_str = build_sample_invoice(Some(currency.clone()));
        let invoice = invoice_str.as_str();
        let response = client
            .get(format!("/q/{invoice}?agent=true"))
            .dispatch()
            .await;
        assert_eq!(response.status(), Status::Ok);
        let body = response.into_string().await.expect("body");
        let _yaml: serde_yaml::Value = serde_yaml::from_str(&body).expect("valid yaml");
    }
}

#[rocket::async_test]
async fn integration_bolt11_invoice_html() {
    let client = test_client().await;

    let currencies = [
        Currency::Bitcoin,
        Currency::BitcoinTestnet,
        Currency::Regtest,
        Currency::Simnet,
        Currency::Signet,
    ];
    for currency in currencies {
        let invoice_str = build_sample_invoice(Some(currency.clone()));
        let invoice = invoice_str.as_str();

        let response = client.get(format!("/q/{invoice}")).dispatch().await;
        assert_eq!(response.status(), Status::Ok);

        let body = response.into_string().await.expect("body");
        
        assert!(has_invoice_table(&body), "response should contain invoice table");
        
        let amount = extract_table_data(&body, "Amount").expect("amount field");
        assert!(amount.contains("₿10"), "should show BIP-177 format");
        
        let description = extract_table_data(&body, "Description").expect("description field");
        assert_eq!(description, "Megacool");
        
        let payment_hash = extract_table_data(&body, "Payment Hash").expect("payment hash field");
        assert_eq!(payment_hash.len(), 64, "payment hash should be 64 hex chars");
        
        let currency_str = extract_table_data(&body, "Currency").expect("currency field");
        match currency {
            Currency::Bitcoin => assert!(currency_str.contains("Bitcoin")),
            Currency::BitcoinTestnet => assert!(currency_str.contains("BitcoinTestnet")),
            Currency::Regtest => assert!(currency_str.contains("Regtest")),
            Currency::Simnet => assert!(currency_str.contains("Simnet")),
            Currency::Signet => assert!(currency_str.contains("Signet")),
        }
    }
}

#[rocket::async_test]
async fn integration_bolt12_offer_html() {
    let client = test_client().await;

    let offer =
        "lno1pqpzwyq2p32x2um5ypmx2cm5dae8x93pqthvwfzadd7jejes8q9lhc4rvjxd022zv5l44g6qah82ru5rdpnpj";
    let response = client.get(format!("/q/{offer}")).dispatch().await;
    assert_eq!(response.status(), Status::Ok);

    let body = response.into_string().await.expect("body");
    
    assert!(has_offer_table(&body), "response should contain offer table");
    
    let amount = extract_table_data(&body, "Amount").expect("amount field");
    assert!(amount.contains("₿10"), "should show BIP-177 format");
    
    let description = extract_table_data(&body, "Description").expect("description field");
    assert_eq!(description, "Test vectors");
}

#[rocket::async_test]
async fn integration_bolt12_offer_yaml_with_agent() {
    let client = test_client().await;

    let offer =
        "lno1pqpzwyq2p32x2um5ypmx2cm5dae8x93pqthvwfzadd7jejes8q9lhc4rvjxd022zv5l44g6qah82ru5rdpnpj";
    let response = client
        .get(format!("/q/{offer}?agent=true"))
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::Ok);

    let body = response.into_string().await.expect("body");
    let _yaml: serde_yaml::Value = serde_yaml::from_str(&body).expect("valid yaml");
}

#[rocket::async_test]
async fn integration_bip353_dns_html() {
    let client = test_client().await;

    let addr = "matt@mattcorallo.com";
    let response = client.get(format!("/q/{addr}")).dispatch().await;

    if response.status() == Status::Ok {
        let body = response.into_string().await.expect("body");
        assert!(
            has_offer_table(&body),
            "BIP353 should resolve to an Offer table"
        );
    } else {
        // Surface the status/body for debugging
        let status = response.status();
        let body = response.into_string().await.unwrap_or_default();
        panic!("BIP353 resolution failed: status={status}, body={body}");
    }
}

#[rocket::async_test]
async fn integration_bip353_dns_yaml_with_agent() {
    let client = test_client().await;

    let addr = "matt@mattcorallo.com";
    let response = client.get(format!("/q/{addr}?agent=true")).dispatch().await;

    if response.status() == Status::Ok {
        let body = response.into_string().await.expect("body");
        let _yaml: serde_yaml::Value = serde_yaml::from_str(&body).expect("valid yaml");
    } else {
        let status = response.status();
        let body = response.into_string().await.unwrap_or_default();
        panic!("BIP353 YAML resolution failed: status={status}, body={body}");
    }
}

#[rocket::async_test]
async fn integration_static_robots_and_agents() {
    let client = test_client().await;

    // robots.txt
    let resp = client.get("/robots.txt").dispatch().await;
    assert_eq!(resp.status(), Status::Ok);
    let robots = resp.into_string().await.expect("robots body");
    assert!(!robots.trim().is_empty());

    // agents.txt
    let resp = client.get("/agents.txt").dispatch().await;
    assert_eq!(resp.status(), Status::Ok);
    let agents = resp.into_string().await.expect("agents body");
    assert!(!agents.trim().is_empty());
}
