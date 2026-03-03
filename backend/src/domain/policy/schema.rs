use serde::{Deserialize, Serialize};

// Policy structures
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Policy {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub region: Option<String>,
    pub industry: Option<String>,
    pub publish_date: Option<String>,
    pub effective_date: Option<String>,
    pub expiration_date: Option<String>,
    pub publish_department: Option<String>,
    pub related_policies: Option<Vec<i64>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetPoliciesReq {
    pub region: Option<String>,
    pub industry: Option<String>,
    pub page: i64,
    pub limit: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetPoliciesRes {
    pub policies: Vec<Policy>,
    pub total: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetPolicyReq {
    pub id: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetPolicyRes {
    pub policy: Policy,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SearchPoliciesReq {
    pub query: String,
    pub page: i64,
    pub limit: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SearchPoliciesRes {
    pub policies: Vec<Policy>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MatchPoliciesReq {
    pub region: Option<String>,
    pub industry: Option<String>,
    pub enterprise_size: Option<String>,
    pub revenue: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MatchPoliciesRes {
    pub policies: Vec<Policy>,
    pub total: i64,
}
