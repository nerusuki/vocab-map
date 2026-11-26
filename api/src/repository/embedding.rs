use crate::db::Language;
use crate::models::Embedding;
use crate::repository;
use crate::repository::Repository;
use crate::schema::{embedding, user_vocab, vocab};

use diesel::dsl::insert_into;
use diesel::prelude::*;
use diesel::result::Error;
use diesel_async::RunQueryDsl;
use pgvector::{Vector, VectorExpressionMethods};

impl repository::Embedding {
    pub async fn insert(
        &self,
        values: Vec<(&str, Language, Vec<f32>)>,
    ) -> Result<Vec<Embedding>, String> {
        let conn = &mut self.get_conn().await;

        let values: Vec<_> = values
            .into_iter()
            .map(|(word, lang, vec)| {
                (
                    embedding::word.eq(word),
                    embedding::lang.eq(lang),
                    embedding::vector.eq(Vector::from(vec)),
                )
            })
            .collect();

        insert_into(embedding::table)
            .values(values)
            .get_results(conn)
            .await
            .map_err(|err: Error| err.to_string())
    }

    pub async fn get_by_words(&self, vocab_ids: &[i32]) -> Result<Vec<Embedding>, &'static str> {
        let mut conn = self.pool.get().await.unwrap();

        embedding::table
            .inner_join(vocab::table.on(vocab::word.eq(embedding::word)))
            .filter(vocab::id.eq_any(vocab_ids))
            .select(Embedding::as_select())
            .get_results(&mut conn)
            .await
            .or(Err("Word not found"))
    }

    pub async fn get_closest_words(
        &self,
        vec: &[f32],
        count: i64,
        user_id: Option<i32>,
        lang: Option<Language>,
    ) -> Result<Vec<(String, f64)>, &'static str> {
        let conn = &mut self.get_conn().await;

        let distance = embedding::vector.l2_distance(Vector::from(vec.to_vec()));

        let mut query = embedding::table
            .inner_join(vocab::table.on(embedding::word.eq(vocab::word)))
            .left_join(
                user_vocab::table.on(vocab::id
                    .eq(user_vocab::vocab)
                    .and(user_vocab::user.eq(user_id.unwrap_or(0)))),
            )
            .order_by(&distance)
            .limit(count)
            .select((embedding::word, &distance))
            .into_boxed();

        if user_id.is_some() {
            query = query.filter(user_vocab::user.is_null());
        }

        if let Some(lang) = lang {
            query = query.filter(embedding::lang.eq(lang));
        }

        query.load(conn).await.or(Err("Could not find words"))
    }

    pub async fn get_by_user(
        &self,
        user_id: i32,
        lang: Option<Language>,
    ) -> Result<Vec<(i32, Embedding)>, &'static str> {
        let conn = &mut self.get_conn().await;

        let mut query = embedding::table
            .inner_join(vocab::table.on(embedding::word.eq(vocab::word)))
            .inner_join(user_vocab::table.on(vocab::id.eq(user_vocab::vocab)))
            .filter(user_vocab::user.eq(user_id))
            .select((user_vocab::vocab, Embedding::as_select()))
            .into_boxed();

        if let Some(lang) = lang {
            query = query.filter(vocab::lang.eq(lang));
        }

        query.load(conn).await.or(Err("Could not load vocab"))
    }
}
