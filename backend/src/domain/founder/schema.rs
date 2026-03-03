use serde::{Deserialize, Serialize};

// Founder structures
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Founder {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub industry: Vec<String>,
    pub region: Option<String>,
    pub company_size: Option<String>,
    pub experience: Option<String>,
    pub skills: Option<String>,
    pub investment_stage: Option<String>,
    pub investment_amount_lower: Option<i64>,
    pub investment_amount_upper: Option<i64>,
    pub introduction: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RegisterFounderReq {
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub industry: Vec<String>,
    pub region: Option<String>,
    pub company_size: Option<String>,
    pub experience: Option<String>,
    pub skills: Option<String>,
    pub investment_stage: Option<String>,
    pub investment_amount_lower: Option<i64>,
    pub investment_amount_upper: Option<i64>,
    pub introduction: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RegisterFounderRes {
    pub id: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetFounderReq {
    pub id: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetFounderRes {
    pub founder: Founder,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateFounderReq {
    pub id: i64,
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub industry: Option<Vec<String>>,
    pub region: Option<String>,
    pub company_size: Option<String>,
    pub experience: Option<String>,
    pub skills: Option<String>,
    pub investment_stage: Option<String>,
    pub investment_amount_lower: Option<i64>,
    pub investment_amount_upper: Option<i64>,
    pub introduction: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateFounderRes {
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SearchFoundersReq {
    pub industry: Option<String>,
    pub region: Option<String>,
    pub investment_stage: Option<String>,
    pub investment_amount_lower: i64,
    pub investment_amount_upper: i64,
    pub page: i64,
    pub limit: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SearchFoundersRes {
    pub founders: Vec<Founder>,
    pub total: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MatchInvestorsReq {
    pub founder_id: i64,
    pub top_n: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MatchInvestorsRes {
    pub investors: Vec<MatchedInvestor>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MatchedInvestor {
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
