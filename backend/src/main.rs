// VC Backend in Rust with Axum
mod config;
mod datasource;
mod domain;
mod infra;
mod state;
mod utils;

use std::error::Error;

use crate::config::config::{AppConfig, parse_config_path_from_args};
use crate::domain::financing::api::{
    api_create_business_plan, api_delete_business_plan, api_get_business_plan,
    api_get_business_plans, api_update_business_plan,
};
use crate::domain::founder::api::{
    api_get_founder, api_match_investors, api_register_founder, api_search_founders,
    api_update_founder,
};
use crate::domain::investor::api::{
    api_get_investor, api_match_founders, api_register_investor, api_search_investors,
    api_update_investor,
};
use crate::domain::news::api::{api_add_news, api_get_news, api_search_news};
use crate::domain::policy::api::{
    api_get_policies, api_get_policy, api_match_policies, api_search_policies,
};
use crate::domain::financing::domain::FinancingDomain;
use crate::domain::founder::domain::FounderDomain;
use crate::domain::investor::domain::InvestorDomain;
use crate::domain::news::domain::NewsDomain;
use crate::domain::policy::domain::PolicyDomain;
use crate::infra::registry::Registry;
use crate::state::state::AppState;

use axum::{Router, routing::post};

fn api_v1_route() -> Router<AppState> {
    Router::new()
        .route("/finance/business/plans", post(api_get_business_plans))
        .route("/finance/business/plan", post(api_get_business_plan))
        .route("/finance/business/create", post(api_create_business_plan))
        .route("/finance/business/update", post(api_update_business_plan))
        .route("/finance/business/delete", post(api_delete_business_plan))
        .route("/founder/register", post(api_register_founder))
        .route("/founder/get", post(api_get_founder))
        .route("/founder/update", post(api_update_founder))
        .route("/founder/search", post(api_search_founders))
        .route("/founder/match-investors", post(api_match_investors))
        .route("/investor/register", post(api_register_investor))
        .route("/investor/get", post(api_get_investor))
        .route("/investor/update", post(api_update_investor))
        .route("/investor/search", post(api_search_investors))
        .route("/investor/match-founders", post(api_match_founders))
        .route("/news/get", post(api_get_news))
        .route("/news/search", post(api_search_news))
        .route("/news/add", post(api_add_news))
        .route("/policy/list", post(api_get_policies))
        .route("/policy/get", post(api_get_policy))
        .route("/policy/search", post(api_search_policies))
        .route("/policy/match", post(api_match_policies))
}

fn app_route() -> Router<AppState> {
    Router::new().nest("/api/v1", api_v1_route())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Load configuration
    let config = match parse_config_path_from_args(std::env::args()) {
        Some(config_path) => AppConfig::load_from_path(&config_path)?,
        None => AppConfig::load()?,
    };

    // Initialize infrastructure registry
    let registry = Registry::new(&config).await?;

    // Create domain instances
    let financing_domain = FinancingDomain::new(&registry);
    let founder_domain = FounderDomain::new(&registry);
    let investor_domain = InvestorDomain::new(&registry);
    let policy_domain = PolicyDomain::new(&registry);
    let news_domain = NewsDomain::new(&registry);

    let app_state = AppState {
        financing_domain,
        founder_domain,
        investor_domain,
        policy_domain,
        news_domain,
    };

    // Create Axum router with basic routes
    let app = app_route().with_state(app_state);

    // Run the server
    let addr = "0.0.0.0:8888";
    println!("Starting server on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
