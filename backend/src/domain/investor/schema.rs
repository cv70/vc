use serde::{Deserialize, Serialize};

// Investor structures
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Investor {
    pub id: i64,
    pub name: String,
    pub company: String,
    pub industry: Vec<String>,
    pub region: Option<String>,
    pub investment_stage: Option<String>,
    pub investment_amount_lower: Option<i64>,
    pub investment_amount_upper: Option<i64>,
    pub introduction: Option<String>,
    pub embedding: Option<Vec<f32>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RegisterInvestorReq {
    pub name: String,
    pub company: String,
    pub industry: Vec<String>,
    pub region: Option<String>,
    pub investment_stage: Option<String>,
    pub investment_amount_lower: Option<i64>,
    pub investment_amount_upper: Option<i64>,
    pub introduction: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RegisterInvestorRes {
    pub id: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetInvestorReq {
    pub id: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetInvestorRes {
    pub investor: Investor,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateInvestorReq {
    pub id: i64,
    pub name: Option<String>,
    pub company: Option<String>,
    pub industry: Option<Vec<String>>,
    pub region: Option<String>,
    pub investment_stage: Option<String>,
    pub investment_amount_lower: Option<i64>,
    pub investment_amount_upper: Option<i64>,
    pub introduction: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateInvestorRes {
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SearchInvestorsReq {
    pub industry: Option<String>,
    pub region: Option<String>,
    pub investment_stage: Option<String>,
    pub investment_amount_lower: i64,
    pub investment_amount_upper: i64,
    pub page: i64,
    pub limit: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SearchInvestorsRes {
    pub investors: Vec<Investor>,
    pub total: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MatchFoundersReq {
    pub investor_id: i64,
    pub top_n: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MatchFoundersRes {
    pub founders: Vec<MatchedFounder>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MatchedFounder {
    pub id: i64,
    pub name: String,
    pub company: String,
    pub industry: Vec<String>,
    pub region: Option<String>,
    pub investment_stage: Option<String>,
    pub investment_amount_lower: Option<i64>,
    pub investment_amount_upper: Option<i64>,
    pub match_reason: String,
    pub score: f32,
}
