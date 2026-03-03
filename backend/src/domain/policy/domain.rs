use std::sync::Arc;

use crate::{
    datasource::{dbdao::dao::DBDao, scylladao::dao::ScyllaDao, vectordao::dao::VectorDao},
    infra::registry::Registry,
};
use super::schema::{GetPoliciesReq, MatchPoliciesReq, Policy};
use sqlx::Row;
// Policy domain module
#[derive(Clone)]
pub struct PolicyDomain {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
    pub vector_dao: Arc<VectorDao>
}

impl PolicyDomain {
    pub fn new(r: &Registry) -> Self {
        Self {
            db_dao: r.db_dao.clone(),
            scylla_dao: r.scylla_dao.clone(),
            vector_dao: r.vector_dao.clone(),
        }
    }

    pub async fn get_policies(&self, req: GetPoliciesReq) -> Vec<Policy> {
        let limit = req.limit.max(1);
        let offset = (req.page.max(1) - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT id, title, content, region, industry, publish_date, effective_date, expiration_date, publish_department, related_policies
            FROM policies
            WHERE ($1::text IS NULL OR region = $1)
              AND ($2::text IS NULL OR industry = $2)
            ORDER BY id DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(req.region)
        .bind(req.industry)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => rows
                .into_iter()
                .map(|row| Policy {
                    id: row.get("id"),
                    title: row.get("title"),
                    content: row.get("content"),
                    region: row.get("region"),
                    industry: row.get("industry"),
                    publish_date: row.get("publish_date"),
                    effective_date: row.get("effective_date"),
                    expiration_date: row.get("expiration_date"),
                    publish_department: row.get("publish_department"),
                    related_policies: row.get("related_policies"),
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    pub async fn get_policy(&self, id: i64) -> Option<Policy> {
        let row = sqlx::query(
            r#"
            SELECT id, title, content, region, industry, publish_date, effective_date, expiration_date, publish_department, related_policies
            FROM policies
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.db_dao.db)
        .await
        .ok()??;

        Some(Policy {
            id: row.get("id"),
            title: row.get("title"),
            content: row.get("content"),
            region: row.get("region"),
            industry: row.get("industry"),
            publish_date: row.get("publish_date"),
            effective_date: row.get("effective_date"),
            expiration_date: row.get("expiration_date"),
            publish_department: row.get("publish_department"),
            related_policies: row.get("related_policies"),
        })
    }

    pub async fn search_policies(&self, query: String, page: i64, limit: i64) -> Vec<Policy> {
        let limit = limit.max(1);
        let offset = (page.max(1) - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT id, title, content, region, industry, publish_date, effective_date, expiration_date, publish_department, related_policies
            FROM policies
            WHERE title ILIKE '%' || $1 || '%' OR content ILIKE '%' || $1 || '%'
            ORDER BY id DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(query)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => rows
                .into_iter()
                .map(|row| Policy {
                    id: row.get("id"),
                    title: row.get("title"),
                    content: row.get("content"),
                    region: row.get("region"),
                    industry: row.get("industry"),
                    publish_date: row.get("publish_date"),
                    effective_date: row.get("effective_date"),
                    expiration_date: row.get("expiration_date"),
                    publish_department: row.get("publish_department"),
                    related_policies: row.get("related_policies"),
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    pub async fn match_policies(&self, req: MatchPoliciesReq) -> Vec<Policy> {
        let mut rows = self
            .get_policies(GetPoliciesReq {
                region: req.region,
                industry: req.industry,
                page: 1,
                limit: 100,
            })
            .await;
        rows.truncate(20);
        rows
    }
}
