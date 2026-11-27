use crate::db::Language;
use crate::models::Vocab;
use crate::{projection, repository, service};

impl service::Vocab {
    pub async fn get(&self, words: &[i32]) -> Result<Vec<Vocab>, &'static str> {
        let vocabs = self.repo.get_by_ids(words).await?;
        Ok(vocabs)
    }

    pub async fn get_user(
        &self,
        user_id: i32,
        lang: Option<Language>,
    ) -> Result<Vec<String>, &'static str> {
        let words = self.repo.get_by_user(user_id, lang).await?;
        Ok(words.into_iter().map(|vocab| vocab.word).collect())
    }

    pub async fn get_user_projected(
        &self,
        user_id: i32,
        lang: Option<Language>,
    ) -> Result<Vec<ProjectedWord>, String> {
        let embedding_repository = repository::Embedding {
            pool: self.pool.clone(),
        };
        let projection_repository = repository::Projection {
            pool: self.pool.clone(),
        };

        let (ids, words, vecs) = embedding_repository
            .get_by_user(user_id, lang)
            .await?
            .into_iter()
            .map(|(id, embedding)| (id, embedding.word, embedding.vector.to_vec()))
            .collect::<(Vec<_>, Vec<_>, Vec<_>)>();

        let word_count = words.len();

        if word_count < 3 {
            return Ok(words
                .into_iter()
                .zip(ids.into_iter())
                .map(|(word, id)| ProjectedWord {
                    id,
                    word,
                    x: 0.5,
                    y: 0.5,
                })
                .collect());
        }

        let perplexity: f32 = ((word_count as f32).sqrt() - 1.51) * 2.0;

        let initial = match lang {
            Some(lang) => projection_repository
                .get_projection(user_id, lang)
                .await
                .and_then(|(json, initial_count)| {
                    let diff: f32 = word_count as f32 - initial_count as f32;
                    if diff as f32 / word_count as f32 > 0.1 {
                        None
                    } else {
                        Some(projection::from_json_map(&ids, json))
                    }
                }),
            None => None,
        };

        let should_reset = initial.is_none();

        let projected = projection::tsne::<2>(vecs, initial, perplexity)?;

        let initial_count = if should_reset {
            Some(projected.len() as i32)
        } else {
            None
        };

        if let Some(lang) = lang {
            let json = projection::to_json_map(&ids, &projected);
            actix_web::rt::spawn(async move {
                projection_repository
                    .insert(user_id, lang, json, initial_count)
                    .await
                    .ok();
            });
        };

        let result = projected
            .into_iter()
            .zip(words.into_iter().zip(ids.into_iter()))
            .map(|([x, y], (word, id))| ProjectedWord { id, word, x, y })
            .collect();

        Ok(result)
    }

    pub async fn add_user(&self, id: i32, user_id: i32) -> Result<&'static str, &'static str> {
        self.repo.add_to_user(id, user_id).await?;
        Ok("Word added successfully")
    }

    pub async fn add_user_from_words(
        &self,
        words: Vec<i32>,
        user_id: i32,
        lang: Option<Language>,
    ) -> Result<String, &'static str> {
        let embedding_service = service::Embedding::new(self.pool.clone());
        let lang = lang.unwrap_or(Language::En);

        let mut words_to_add = embedding_service
            .predict(words, 1, Some(user_id), Some(lang))
            .await?;
        let word_to_add = words_to_add.pop().unwrap().0;

        let word = match self.repo.get_by_word(&word_to_add, Some(lang)).await {
            Ok(word) => word,
            Err(_) => self.repo.insert(&word_to_add, lang).await?,
        };

        self.repo.add_to_user(word.id, user_id).await?;

        Ok(word_to_add)
    }

    pub async fn delete_user_words(
        &self,
        words: Vec<i32>,
        user_id: i32,
    ) -> Result<&'static str, &'static str> {
        self.repo.delete_from_user(&words, user_id).await?;

        Ok("Words deleted successfully")
    }

    pub async fn search(
        &self,
        search: &str,
        lang: Option<Language>,
    ) -> Result<Vec<SearchResult>, &'static str> {
        let words = self.repo.search(search, 20, lang).await?;
        let words = words
            .into_iter()
            .map(|vocab| SearchResult {
                id: vocab.id,
                word: vocab.word,
            })
            .collect();

        Ok(words)
    }
}

#[derive(serde::Serialize)]
pub struct ProjectedWord {
    pub id: i32,
    pub word: String,
    pub x: f32,
    pub y: f32,
}

#[derive(serde::Serialize)]
pub struct SearchResult {
    pub id: i32,
    pub word: String,
}
