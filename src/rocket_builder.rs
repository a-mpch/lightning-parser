use crate::{bip353, invoice_parser};
use crate::invoice_parser::ParsedData;
use askama::Template;
use bip353::{TrustDnsResolver, is_bip353_address, parse_bip353_address, resolve_bip353_address};
use rocket::fs::FileServer;
use rocket::response::content;
use rocket::{get, post, routes};

#[derive(Template)]
#[template(path = "pages/query.html", escape = "none")]
struct QueryPage<'a> {
    parsed_data: &'a invoice_parser::ParsedData,
    original_input: &'a str,
}

#[derive(Template)]
#[template(path = "pages/home.html")]
struct HomePage;

#[derive(Template)]
#[template(path = "pages/error.html")]
struct ErrorPage<'a> {
    error_message: &'a str,
    original_input: &'a str,
}

#[get("/")]
fn index()
-> Result<content::RawHtml<String>, rocket::response::status::Custom<content::RawHtml<String>>> {
    use rocket::{http::Status, response::status};

    let page = HomePage;
    match page.render() {
        Ok(html) => Ok(content::RawHtml(html)),
        Err(_) => Err(status::Custom(
            Status::InternalServerError,
            content::RawHtml("Failed to render home template".to_string()),
        )),
    }
}

#[post("/parse-invoice", data = "<invoice_data>")]
fn parse_invoice(
    invoice_data: rocket::serde::json::Json<serde_json::Value>,
) -> rocket::serde::json::Json<invoice_parser::ParseResult> {
    let invoice_str = invoice_data["invoice"].as_str().unwrap_or("");
    let result = invoice_parser::parse_lightning_data(invoice_str);
    rocket::serde::json::Json(result)
}

#[get("/q/<invoice>?<agent>")]
async fn query_invoice(
    invoice: &str,
    agent: Option<bool>,
) -> Result<content::RawHtml<String>, rocket::response::status::Custom<content::RawHtml<String>>> {
    let is_agent = agent.unwrap_or(false);

    if is_bip353_address(invoice) {
        match parse_bip353_address(invoice) {
            Ok(bip353_addr) => match TrustDnsResolver::new() {
                Ok(resolver) => match resolve_bip353_address(&bip353_addr, &resolver).await {
                    Ok(lightning_offer) => {
                        return parse_and_format_result(&lightning_offer, is_agent);
                    }
                    Err(bip353_error) => return format_error(bip353_error.error, invoice.to_string(), is_agent),
                },
                Err(resolver_error) => {
                    return format_error(format!("DNS resolver error: {resolver_error}"), invoice.to_string(), is_agent);
                }
            },
            Err(parse_error) => return format_error(parse_error.error, invoice.to_string(), is_agent),
        }
    }

    // Not a BIP353 address, try parsing as regular Lightning data
    parse_and_format_result(invoice, is_agent)
}

fn parse_and_format_result(
    data: &str,
    is_agent: bool,
) -> Result<content::RawHtml<String>, rocket::response::status::Custom<content::RawHtml<String>>> {
    use invoice_parser::parse_lightning_data;
    use rocket::{http::Status, response::status};

    match parse_lightning_data(data) {
        Ok(parsed_data) => {
            if is_agent {
                match serde_yaml::to_string(&parsed_data) {
                    Ok(yaml) => Ok(content::RawHtml(format!("<pre>{}</pre>", yaml))),
                    Err(_) => Err(status::Custom(
                        Status::InternalServerError,
                        content::RawHtml("Failed to serialize to YAML".to_string()),
                    )),
                }
            } else {
                let page = QueryPage { parsed_data: &parsed_data, original_input: data };
                match page.render() {
                    Ok(html) => Ok(content::RawHtml(html)),
                    Err(_) => Err(status::Custom(
                        Status::InternalServerError,
                        content::RawHtml("Failed to render template".to_string()),
                    )),
                }
            }
        }
        Err(error) => format_error(error.error, data.to_string(), is_agent),
    }
}

fn format_error(
    error_msg: String,
    original_input: String,
    is_agent: bool,
) -> Result<content::RawHtml<String>, rocket::response::status::Custom<content::RawHtml<String>>> {
    use rocket::{http::Status, response::status};
    if is_agent {
        Err(status::Custom(
            Status::BadRequest,
            content::RawHtml(error_msg),
        ))
    } else {
        // For non-agent requests, render the styled error template
        let error_page = ErrorPage {
            error_message: &error_msg,
            original_input: &original_input,
        };
        match error_page.render() {
            Ok(html) => Err(status::Custom(
                Status::BadRequest,
                content::RawHtml(html),
            )),
            Err(_) => Err(status::Custom(
                Status::BadRequest,
                content::RawHtml(format!("<h3>Error</h3><p>{}</p>", error_msg)),
            )),
        }
    }
}

pub fn build_rocket() -> rocket::Rocket<rocket::Build> {
    rocket::build()
        .mount("/", routes![index, parse_invoice, query_invoice])
        .mount("/", FileServer::from(rocket::fs::relative!("public")))
}
