use axum::extract::{Json, State};
use axum::response::IntoResponse;
use crate::state::state::AppState;
use super::schema::{GetPoliciesReq, GetPolicyReq, SearchPoliciesReq, MatchPoliciesReq};
use crate::utils::http::ApiResponse;

/// Get policies list
pub async fn api_get_policies(
    State(state): State<AppState>,
    Json(req): Json<GetPoliciesReq>,
) -> impl IntoResponse {
    let policies = state.policy_domain.get_policies(req).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(policies),
    }
}

/// Get policy by ID
pub async fn api_get_policy(State(state): State<AppState>, Json(req): Json<GetPolicyReq>) -> impl IntoResponse {
    match state.policy_domain.get_policy(req.id).await {
        Some(policy) => ApiResponse {
            code: 200,
            message: None,
            data: Some(policy),
        },
        None => ApiResponse {
            code: 404,
            message: Some("policy not found".to_string()),
            data: None,
        }
    }
}

/// Search policies by keywords
pub async fn api_search_policies(State(state): State<AppState>, Json(req): Json<SearchPoliciesReq>) -> impl IntoResponse {
    let policies = state.policy_domain.search_policies(req.query.clone(), req.page, req.limit).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(policies),
    }
}

/// Match policies for enterprise
pub async fn api_match_policies(State(state): State<AppState>, Json(req): Json<MatchPoliciesReq>) -> impl IntoResponse {
    let result = state.policy_domain.match_policies(req).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(result),
    }
}
