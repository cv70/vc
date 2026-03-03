use anyhow::Result;
use sqlx::Row;

use super::domain::FounderDomain;
use crate::domain::founder::schema::{
    Founder, MatchInvestorsReq, MatchedInvestor, RegisterFounderReq, RegisterFounderRes,
    SearchFoundersReq, UpdateFounderReq, UpdateFounderRes,
};
use crate::domain::investor::schema::Investor;

impl FounderDomain {
    pub async fn register_founder(&self, req: RegisterFounderReq) -> Result<RegisterFounderRes> {
        let row = sqlx::query(
            r#"
            INSERT INTO founders
            (name, email, phone, industry, region, company_size, experience, skills, investment_stage, investment_amount_lower, investment_amount_upper, introduction)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING id
            "#,
        )
        .bind(req.name)
        .bind(req.email)
        .bind(req.phone)
        .bind(req.industry)
        .bind(req.region)
        .bind(req.company_size)
        .bind(req.experience)
        .bind(req.skills)
        .bind(req.investment_stage)
        .bind(req.investment_amount_lower)
        .bind(req.investment_amount_upper)
        .bind(req.introduction)
        .fetch_one(&self.db_dao.db)
        .await?;

        let id: i64 = row.get("id");
        Ok(RegisterFounderRes { id: id.to_string() })
    }

    pub async fn get_founder(&self, id: i64) -> Option<Founder> {
        let row = sqlx::query(
            r#"
            SELECT id, name, email, phone, industry, region, company_size, experience, skills, investment_stage, investment_amount_lower, investment_amount_upper, introduction
            FROM founders
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.db_dao.db)
        .await
        .ok()??;

        Some(Founder {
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
        })
    }

    pub async fn update_founder(&self, id: i64, req: UpdateFounderReq) -> Result<UpdateFounderRes> {
        sqlx::query(
            r#"
            UPDATE founders
            SET name = COALESCE($1, name),
                email = COALESCE($2, email),
                phone = COALESCE($3, phone),
                industry = COALESCE($4, industry),
                region = COALESCE($5, region),
                company_size = COALESCE($6, company_size),
                experience = COALESCE($7, experience),
                skills = COALESCE($8, skills),
                investment_stage = COALESCE($9, investment_stage),
                investment_amount_lower = COALESCE($10, investment_amount_lower),
                investment_amount_upper = COALESCE($11, investment_amount_upper),
                introduction = COALESCE($12, introduction)
            WHERE id = $13
            "#,
        )
        .bind(req.name)
        .bind(req.email)
        .bind(req.phone)
        .bind(req.industry)
        .bind(req.region)
        .bind(req.company_size)
        .bind(req.experience)
        .bind(req.skills)
        .bind(req.investment_stage)
        .bind(req.investment_amount_lower)
        .bind(req.investment_amount_upper)
        .bind(req.introduction)
        .bind(id)
        .execute(&self.db_dao.db)
        .await?;

        Ok(UpdateFounderRes {
            message: "founder updated successfully".to_string(),
        })
    }

    pub async fn search_founders(&self, req: SearchFoundersReq) -> Vec<Founder> {
        let rows = sqlx::query(
            r#"
            SELECT id, name, email, phone, industry, region, company_size, experience, skills, investment_stage, investment_amount_lower, investment_amount_upper, introduction
            FROM founders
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
        .bind(req.limit.max(1))
        .bind((req.page.max(1) - 1) * req.limit.max(1))
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => rows
                .into_iter()
                .map(|row| Founder {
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
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    pub async fn match_investors(&self, req: MatchInvestorsReq) -> Vec<MatchedInvestor> {
        let founder = match self.get_founder(req.founder_id).await {
            Some(f) => f,
            None => return Vec::new(),
        };

        let investors = sqlx::query(
            r#"
            SELECT id, name, company, industry, region, investment_stage, investment_amount_lower, investment_amount_upper, introduction, embedding
            FROM investors
            ORDER BY id DESC
            LIMIT $1
            "#,
        )
        .bind((req.top_n.max(1) * 5).max(20))
        .fetch_all(&self.db_dao.db)
        .await;

        let mut matched = Vec::new();
        if let Ok(rows) = investors {
            for row in rows {
                let investor = Investor {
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
                };

                let (score, reason) = compute_founder_investor_match(&founder, &investor);
                if score > 0.0 {
                    matched.push(MatchedInvestor {
                        id: investor.id,
                        name: investor.name,
                        company: investor.company,
                        industry: investor.industry,
                        region: investor.region,
                        investment_stage: investor.investment_stage,
                        investment_amount_lower: investor.investment_amount_lower,
                        investment_amount_upper: investor.investment_amount_upper,
                        match_reason: reason,
                        score,
                    });
                }
            }
        }

        matched.sort_by(|a, b| b.score.total_cmp(&a.score));
        matched.truncate(req.top_n.max(1) as usize);
        matched
    }
}

fn compute_founder_investor_match(founder: &Founder, investor: &Investor) -> (f32, String) {
    let mut score = 0.0_f32;
    let mut reasons = Vec::new();

    let industry_hit = founder
        .industry
        .iter()
        .any(|fi| investor.industry.iter().any(|ii| ii == fi));
    if industry_hit {
        score += 0.45;
        reasons.push("行业匹配".to_string());
    }

    if founder.region.is_some() && founder.region == investor.region {
        score += 0.20;
        reasons.push("地区匹配".to_string());
    }

    if founder.investment_stage.is_some() && founder.investment_stage == investor.investment_stage {
        score += 0.20;
        reasons.push("轮次匹配".to_string());
    }

    if let (Some(f_low), Some(f_high), Some(i_low), Some(i_high)) = (
        founder.investment_amount_lower,
        founder.investment_amount_upper,
        investor.investment_amount_lower,
        investor.investment_amount_upper,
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

#[cfg(test)]
mod tests {
    use super::compute_founder_investor_match;
    use crate::domain::founder::schema::Founder;
    use crate::domain::investor::schema::Investor;

    #[test]
    fn should_compute_positive_score_for_overlapping_profile() {
        let founder = Founder {
            id: 1,
            name: "F".to_string(),
            email: "f@test.com".to_string(),
            phone: None,
            industry: vec!["AI".to_string()],
            region: Some("Shanghai".to_string()),
            company_size: None,
            experience: None,
            skills: None,
            investment_stage: Some("A".to_string()),
            investment_amount_lower: Some(100),
            investment_amount_upper: Some(300),
            introduction: None,
        };
        let investor = Investor {
            id: 2,
            name: "I".to_string(),
            company: "C".to_string(),
            industry: vec!["AI".to_string()],
            region: Some("Shanghai".to_string()),
            investment_stage: Some("A".to_string()),
            investment_amount_lower: Some(50),
            investment_amount_upper: Some(500),
            introduction: None,
            embedding: None,
        };

        let (score, reason) = compute_founder_investor_match(&founder, &investor);
        assert!(score > 0.8);
        assert!(reason.contains("行业匹配"));
    }
}
