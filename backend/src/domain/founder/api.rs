use axum::extract::{State, Json};
use axum::response::IntoResponse;
use crate::state::state::AppState;
use super::schema::{RegisterFounderReq, GetFounderReq, UpdateFounderReq, SearchFoundersReq, SearchFoundersRes, MatchInvestorsReq};
use crate::utils::http::ApiResponse;

/// Register a new founder
pub async fn api_register_founder(State(state): State<AppState>, Json(req): Json<RegisterFounderReq>) -> impl IntoResponse {
    match state.founder_domain.register_founder(req).await {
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

/// Get founder by ID
pub async fn api_get_founder(State(state): State<AppState>, Json(req): Json<GetFounderReq>) -> impl IntoResponse {
    match state.founder_domain.get_founder(req.id).await {
        Some(founder) => ApiResponse {
            code: 200,
            message: None,
            data: Some(founder),
        },
        None => ApiResponse {
            code: 404,
            message: Some("founder not found".to_string()),
            data: None,
        }
    }
}

/// Update founder information
pub async fn api_update_founder(State(state): State<AppState>, Json(req): Json<UpdateFounderReq>) -> impl IntoResponse {
    match state.founder_domain.update_founder(req.id, req).await {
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

/// Search founders
pub async fn api_search_founders(
    State(state): State<AppState>,
    Json(req): Json<SearchFoundersReq>,
) -> impl IntoResponse {
    let founders = state.founder_domain.search_founders(req).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(SearchFoundersRes { founders, total: 0 }),
    }
}

/// Match investors for a founder
pub async fn api_match_investors(State(state): State<AppState>, Json(req): Json<MatchInvestorsReq>) -> impl IntoResponse {
    let investors = state.founder_domain.match_investors(req).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(investors),
    }
}
