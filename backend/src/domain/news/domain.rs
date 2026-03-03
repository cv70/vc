use std::sync::Arc;

use crate::{
    datasource::{dbdao::dao::DBDao, scylladao::dao::ScyllaDao, vectordao::dao::VectorDao},
    infra::registry::Registry,
};
use anyhow::Result;
use super::schema::{AddNewsReq, AddNewsRes, GetNewsReq, News, SearchNewsReq};
use sqlx::Row;

// News domain module
#[derive(Clone)]
pub struct NewsDomain {
    // Fields to be defined
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
    pub vector_dao: Arc<VectorDao>
}

impl NewsDomain {
    pub fn new(r: &Registry) -> Self {
        Self {
            db_dao: r.db_dao.clone(),
            scylla_dao: r.scylla_dao.clone(),
            vector_dao: r.vector_dao.clone(),
        }
    }

    pub async fn get_news(&self, req: GetNewsReq) -> Option<News> {
        let row = sqlx::query(
            r#"
            SELECT id, title, content, category, region, industry, publish_date, source, likes, views
            FROM news
            WHERE id = $1
            "#,
        )
        .bind(req.id)
        .fetch_optional(&self.db_dao.db)
        .await
        .ok()??;

        Some(News {
            id: row.get("id"),
            title: row.get("title"),
            content: row.get("content"),
            category: row.get("category"),
            region: row.get("region"),
            industry: row.get("industry"),
            publish_date: row.get("publish_date"),
            source: row.get("source"),
            likes: row.get("likes"),
            views: row.get("views"),
        })
    }

    pub async fn search_news(&self, req: SearchNewsReq) -> (Vec<News>, i64) {
        let limit = req.limit.max(1);
        let offset = (req.page.max(1) - 1) * limit;

        let rows = sqlx::query(
            r#"
            SELECT id, title, content, category, region, industry, publish_date, source, likes, views
            FROM news
            WHERE (title ILIKE '%' || $1 || '%' OR content ILIKE '%' || $1 || '%')
              AND ($2::text IS NULL OR category = $2)
              AND ($3::text IS NULL OR region = $3)
              AND ($4::text IS NULL OR industry = $4)
            ORDER BY id DESC
            LIMIT $5 OFFSET $6
            "#,
        )
        .bind(req.query)
        .bind(req.category)
        .bind(req.region)
        .bind(req.industry)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => {
                let news = rows
                    .into_iter()
                    .map(|row| News {
                        id: row.get("id"),
                        title: row.get("title"),
                        content: row.get("content"),
                        category: row.get("category"),
                        region: row.get("region"),
                        industry: row.get("industry"),
                        publish_date: row.get("publish_date"),
                        source: row.get("source"),
                        likes: row.get("likes"),
                        views: row.get("views"),
                    })
                    .collect::<Vec<_>>();
                let total = news.len() as i64;
                (news, total)
            }
            Err(_) => (Vec::new(), 0),
        }
    }

    pub async fn add_news(&self, req: AddNewsReq) -> Result<AddNewsRes> {
        let row = sqlx::query(
            r#"
            INSERT INTO news (title, content, category, region, industry, source, likes, views)
            VALUES ($1, $2, $3, $4, $5, $6, 0, 0)
            RETURNING id
            "#,
        )
        .bind(req.title)
        .bind(req.content)
        .bind(req.category)
        .bind(req.region)
        .bind(req.industry)
        .bind(req.source)
        .fetch_one(&self.db_dao.db)
        .await?;
        Ok(AddNewsRes { id: row.get("id") })
    }
}
