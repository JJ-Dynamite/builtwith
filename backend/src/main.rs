use axum::{extract::Json, routing::{get, post}, Router, http::StatusCode};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Deserialize)]
struct AnalyzeRequest { url: String }

#[derive(Serialize)]
struct TechItem { name: String, category: String, confidence: f64 }

#[derive(Serialize)]
struct AnalyzeResponse { url: String, technologies: Vec<TechItem>, score: f64 }

async fn health() -> &'static str { "OK" }

async fn root() -> &'static str { "BuiltWith API - Tech Stack Detection" }

async fn analyze(Json(req): Json<AnalyzeRequest>) -> Result<Json<AnalyzeResponse>, StatusCode> {
    let resp = reqwest::get(&req.url).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    let html = resp.text().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let document = scraper::Html::parse_document(&html);
    let mut techs = Vec::new();
    
    if html.contains("wp-content") { techs.push(TechItem { name: "WordPress".into(), category: "CMS".into(), confidence: 0.95 }); }
    if html.contains("next") || html.contains("__NEXT_DATA__") { techs.push(TechItem { name: "Next.js".into(), category: "Framework".into(), confidence: 0.9 }); }
    if html.contains("react") || html.contains("reactroot") { techs.push(TechItem { name: "React".into(), category: "Library".into(), confidence: 0.85 }); }
    if html.contains("angular") { techs.push(TechItem { name: "Angular".into(), category: "Framework".into(), confidence: 0.8 }); }
    if html.contains("vue") { techs.push(TechItem { name: "Vue.js".into(), category: "Framework".into(), confidence: 0.8 }); }
    if html.contains("jquery") || html.contains("jQuery") { techs.push(TechItem { name: "jQuery".into(), category: "Library".into(), confidence: 0.9 }); }
    if html.contains("bootstrap") { techs.push(TechItem { name: "Bootstrap".into(), category: "CSS Framework".into(), confidence: 0.9 }); }
    if html.contains("tailwind") { techs.push(TechItem { name: "Tailwind CSS".into(), category: "CSS Framework".into(), confidence: 0.85 }); }
    if html.contains("ga.js") || html.contains("analytics.js") || html.contains("gtag") { techs.push(TechItem { name: "Google Analytics".into(), category: "Analytics".into(), confidence: 0.9 }); }
    if html.contains("gtm.js") { techs.push(TechItem { name: "Google Tag Manager".into(), category: "Tag Manager".into(), confidence: 0.95 }); }
    if html.contains("shopify") { techs.push(TechItem { name: "Shopify".into(), category: "E-commerce".into(), confidence: 0.9 }); }
    if html.contains("woocommerce") { techs.push(TechItem { name: "WooCommerce".into(), category: "E-commerce".into(), confidence: 0.9 }); }
    if html.contains("squarespace") { techs.push(TechItem { name: "Squarespace".into(), category: "CMS".into(), confidence: 0.85 }); }
    if html.contains("wix.com") { techs.push(TechItem { name: "Wix".into(), category: "CMS".into(), confidence: 0.9 }); }
    if html.contains("cloudflare") { techs.push(TechItem { name: "Cloudflare".into(), category: "CDN".into(), confidence: 0.85 }); }
    if html.contains("cdn.jsdelivr.net") { techs.push(TechItem { name: "jsDelivr".into(), category: "CDN".into(), confidence: 0.9 }); }
    if html.contains("stripe") { techs.push(TechItem { name: "Stripe".into(), category: "Payment".into(), confidence: 0.85 }); }
    if html.contains("hotjar") { techs.push(TechItem { name: "Hotjar".into(), category: "Analytics".into(), confidence: 0.9 }); }
    if html.contains("intercom") { techs.push(TechItem { name: "Intercom".into(), category: "Chat".into(), confidence: 0.85 }); }
    if html.contains("hubspot") { techs.push(TechItem { name: "HubSpot".into(), category: "CRM".into(), confidence: 0.85 }); }
    
    if techs.is_empty() {
        techs.push(TechItem { name: "Unknown".into(), category: "Unknown".into(), confidence: 0.0 });
    }
    
    let score = techs.iter().map(|t| t.confidence).sum::<f64>() / techs.len() as f64;
    Ok(Json(AnalyzeResponse { url: req.url, technologies: techs, score }))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::init();
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/analyze", post(analyze));
    let addr = SocketAddr::from(([0, 0, 0, 0], 3001));
    println!("BuiltWith running on {}", addr);
    axum::Server::bind(&addr).serve(app.into_make_service()).await.unwrap();
}
