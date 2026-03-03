use std::sync::Arc;

use crate::{
    datasource::{dbdao::dao::DBDao, scylladao::dao::ScyllaDao, vectordao::dao::VectorDao},
    infra::registry::Registry,
};
use anyhow::Result;
use super::schema::{
    Investor, MatchFoundersReq, MatchedFounder, RegisterInvestorReq, RegisterInvestorRes,
    SearchInvestorsReq, UpdateInvestorReq, UpdateInvestorRes,
};
use sqlx::Row;
use crate::domain::founder::schema::Founder;
// News domain module
#[derive(Clone)]
pub struct InvestorDomain {
    // Fields to be defined
    db_dao: Arc<DBDao>,
    scylla_dao: Arc<ScyllaDao>,
    vector_dao: Arc<VectorDao>
}

impl InvestorDomain {
    pub fn new(r: &Registry) -> Self {
        Self {
            db_dao: r.db_dao.clone(),
            scylla_dao: r.scylla_dao.clone(),
            vector_dao: r.vector_dao.clone(),
        }
    }

    pub async fn register_investor(&self, req: RegisterInvestorReq) -> Result<RegisterInvestorRes> {
        let row = sqlx::query(
            r#"
            INSERT INTO investors
            (name, company, industry, region, investment_stage, investment_amount_lower, investment_amount_upper, introduction)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id
            "#,
        )
        .bind(req.name)
        .bind(req.company)
        .bind(req.industry)
        .bind(req.region)
        .bind(req.investment_stage)
        .bind(req.investment_amount_lower)
        .bind(req.investment_amount_upper)
        .bind(req.introduction)
        .fetch_one(&self.db_dao.db)
        .await?;

        Ok(RegisterInvestorRes {
            id: row.get::<i64, _>("id").to_string(),
        })
    }

    pub async fn get_investor(&self, id: i64) -> Option<Investor> {
        let row = sqlx::query(
            r#"
            SELECT id, name, company, industry, region, investment_stage, investment_amount_lower, investment_amount_upper, introduction, embedding
            FROM investors
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.db_dao.db)
        .await
        .ok()??;

        Some(Investor {
            id: row.get("id"),
            name: row.get("name"),
            company: row.get("company"),
            industry: row.get("industry"),
            region: row.get("region"),
            investment_stage: row.get("investment_stage"),
            investment_amount_lower: row.get("investment_amount_lower"),
            investment_amount_upper: row.get("investment_amount_upper"),
            introduction: row.get("introduction"),
            embedding: row.get("embedding"),
        })
    }

    pub async fn update_investor(&self, req: UpdateInvestorReq) -> Result<UpdateInvestorRes> {
        sqlx::query(
            r#"
            UPDATE investors
            SET name = COALESCE($1, name),
                company = COALESCE($2, company),
                industry = COALESCE($3, industry),
                region = COALESCE($4, region),
                investment_stage = COALESCE($5, investment_stage),
                investment_amount_lower = COALESCE($6, investment_amount_lower),
                investment_amount_upper = COALESCE($7, investment_amount_upper),
                introduction = COALESCE($8, introduction)
            WHERE id = $9
            "#,
        )
        .bind(req.name)
        .bind(req.company)
        .bind(req.industry)
        .bind(req.region)
        .bind(req.investment_stage)
        .bind(req.investment_amount_lower)
        .bind(req.investment_amount_upper)
        .bind(req.introduction)
        .bind(req.id)
        .execute(&self.db_dao.db)
        .await?;

        Ok(UpdateInvestorRes {
            message: "investor updated successfully".to_string(),
        })
    }

    pub async fn search_investors(&self, req: SearchInvestorsReq) -> (Vec<Investor>, i64) {
        let limit = req.limit.max(1);
        let offset = (req.page.max(1) - 1) * limit;

        let rows = sqlx::query(
            r#"
            SELECT id, name, company, industry, region, investment_stage, investment_amount_lower, investment_amount_upper, introduction, embedding
            FROM investors
            WHERE ($1::text IS NULL OR $1 = ANY(industry))
              AND ($2::text IS NULL OR region = $2)
              AND ($3::text IS NULL OR investment_stage = $3)
              AND (investment_amount_upper IS NULL OR investment_amount_upper >= $4)
              AND (investment_amount_lower IS NULL OR investment_amount_lower <= $5)
            ORDER BY id DESC
            LIMIT $6 OFFSET $7
            "#,
        )
        .bind(req.industry)
        .bind(req.region)
        .bind(req.investment_stage)
        .bind(req.investment_amount_lower)
        .bind(req.investment_amount_upper)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => {
                let investors: Vec<Investor> = rows
                    .into_iter()
                    .map(|row| Investor {
                        id: row.get("id"),
                        name: row.get("name"),
                        company: row.get("company"),
                        industry: row.get("industry"),
                        region: row.get("region"),
                        investment_stage: row.get("investment_stage"),
                        investment_amount_lower: row.get("investment_amount_lower"),
                        investment_amount_upper: row.get("investment_amount_upper"),
                        introduction: row.get("introduction"),
                        embedding: row.get("embedding"),
                    })
                    .collect();
                let total = investors.len() as i64;
                (investors, total)
            }
            Err(_) => (Vec::new(), 0),
        }
    }

    pub async fn match_founders(&self, req: MatchFoundersReq) -> Result<Vec<MatchedFounder>> {
        let investor = match self.get_investor(req.investor_id).await {
            Some(i) => i,
            None => return Ok(Vec::new()),
        };

        let rows = sqlx::query(
            r#"
            SELECT id, name, email, phone, industry, region, company_size, experience, skills, investment_stage, investment_amount_lower, investment_amount_upper, introduction
            FROM founders
            ORDER BY id DESC
            LIMIT $1
            "#,
        )
        .bind((req.top_n.max(1) * 5).max(20))
        .fetch_all(&self.db_dao.db)
        .await?;

        let mut matched = Vec::new();
        for row in rows {
            let founder = Founder {
                id: row.get("id"),
                name: row.get("name"),
                email: row.get("email"),
                phone: row.get("phone"),
                industry: row.get("industry"),
                region: row.get("region"),
                company_size: row.get("company_size"),
                experience: row.get("experience"),
                skills: row.get("skills"),
                investment_stage: row.get("investment_stage"),
                investment_amount_lower: row.get("investment_amount_lower"),
                investment_amount_upper: row.get("investment_amount_upper"),
                introduction: row.get("introduction"),
            };

            let (score, reason) = compute_investor_founder_match(&investor, &founder);
            if score > 0.0 {
                matched.push(MatchedFounder {
                    id: founder.id,
                    name: founder.name,
                    company: founder.company_size.unwrap_or_else(|| "N/A".to_string()),
                    industry: founder.industry,
                    region: founder.region,
                    investment_stage: founder.investment_stage,
                    investment_amount_lower: founder.investment_amount_lower,
                    investment_amount_upper: founder.investment_amount_upper,
                    match_reason: reason,
                    score,
                });
            }
        }

        matched.sort_by(|a, b| b.score.total_cmp(&a.score));
        matched.truncate(req.top_n.max(1) as usize);
        Ok(matched)
    }
}

fn compute_investor_founder_match(investor: &Investor, founder: &Founder) -> (f32, String) {
    let mut score = 0.0_f32;
    let mut reasons = Vec::new();
    let industry_hit = investor
        .industry
        .iter()
        .any(|ii| founder.industry.iter().any(|fi| fi == ii));
    if industry_hit {
        score += 0.45;
        reasons.push("行业匹配".to_string());
    }
    if investor.region.is_some() && investor.region == founder.region {
        score += 0.20;
        reasons.push("地区匹配".to_string());
    }
    if investor.investment_stage.is_some() && investor.investment_stage == founder.investment_stage {
        score += 0.20;
        reasons.push("轮次匹配".to_string());
    }
    if let (Some(i_low), Some(i_high), Some(f_low), Some(f_high)) = (
        investor.investment_amount_lower,
        investor.investment_amount_upper,
        founder.investment_amount_lower,
        founder.investment_amount_upper,
    ) {
        if i_low <= f_high && i_high >= f_low {
            score += 0.15;
            reasons.push("金额区间匹配".to_string());
        }
    }

    if reasons.is_empty() {
        (0.0, "匹配度较低".to_string())
    } else {
        (score, reasons.join("、"))
    }
}
