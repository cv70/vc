use axum::extract::{State, Json};
use axum::response::IntoResponse;
use crate::state::state::AppState;
use super::schema::{RegisterInvestorReq, GetInvestorReq, UpdateInvestorReq, SearchInvestorsReq, SearchInvestorsRes, MatchFoundersReq};
use crate::utils::http::ApiResponse;

/// Register a new investor
pub async fn api_register_investor(State(state): State<AppState>, Json(req): Json<RegisterInvestorReq>) -> impl IntoResponse {
    match state.investor_domain.register_investor(req).await {
        Ok(result) => ApiResponse {
            code: 200,
            message: None,
            data: Some(result),
        },
        Err(e) => ApiResponse {
            code: 500,
            message: Some(e.to_string()),
            data: None,
        }
    }
}

/// Get investor by ID
pub async fn api_get_investor(State(state): State<AppState>, Json(req): Json<GetInvestorReq>) -> impl IntoResponse {
    match state.investor_domain.get_investor(req.id).await {
        Some(investor) => ApiResponse {
            code: 200,
            message: None,
            data: Some(investor),
        },
        None => ApiResponse {
            code: 404,
            message: Some("investor not found".to_string()),
            data: None,
        }
    }
}

/// Update investor information
pub async fn api_update_investor(State(state): State<AppState>, Json(req): Json<UpdateInvestorReq>) -> impl IntoResponse {
    match state.investor_domain.update_investor(req).await {
        Ok(result) => ApiResponse {
            code: 200,
            message: None,
            data: Some(result),
        },
        Err(e) => ApiResponse {
            code: 500,
            message: Some(e.to_string()),
            data: None,
        }
    }
}

/// Search investors
pub async fn api_search_investors(
    State(state): State<AppState>,
    Json(req): Json<SearchInvestorsReq>,
) -> impl IntoResponse {
    let (investors, total) = state.investor_domain.search_investors(req).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(SearchInvestorsRes { investors, total }),
    }
}

/// Match founders for an investor
pub async fn api_match_founders(State(state): State<AppState>, Json(req): Json<MatchFoundersReq>) -> impl IntoResponse {
    match state.investor_domain.match_founders(req).await {
        Ok(founders) => ApiResponse {
            code: 200,
            message: None,
            data: Some(founders),
        },
        Err(e) => ApiResponse {
            code: 500,
            message: Some(e.to_string()),
            data: None,
        }
    }
}
