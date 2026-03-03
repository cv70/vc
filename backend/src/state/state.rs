use crate::domain::{
    financing::domain::FinancingDomain, founder::domain::FounderDomain,
    investor::domain::InvestorDomain, news::domain::NewsDomain, policy::domain::PolicyDomain,
};

#[derive(Clone)]
pub struct AppState {
    pub financing_domain: FinancingDomain,
    pub founder_domain: FounderDomain,
    pub investor_domain: InvestorDomain,
    pub news_domain: NewsDomain,
    pub policy_domain: PolicyDomain,
}
