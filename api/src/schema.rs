// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "language"))]
    pub struct Language;
}

diesel::table! {
    use diesel::sql_types::*;
    use pgvector::sql_types::*;
    use super::sql_types::Language;

    embedding (word) {
        word -> Varchar,
        vector -> Vector,
        lang -> Language,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use pgvector::sql_types::*;
    use super::sql_types::Language;

    projection (user, lang) {
        user -> Int4,
        lang -> Language,
        #[sql_name = "projection"]
        projection_ -> Jsonb,
        initial_count -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use pgvector::sql_types::*;

    user (id) {
        id -> Int4,
        name -> Varchar,
        password -> Varchar,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use pgvector::sql_types::*;

    user_vocab (user, vocab) {
        user -> Int4,
        vocab -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use pgvector::sql_types::*;
    use super::sql_types::Language;

    vocab (id) {
        id -> Int4,
        word -> Varchar,
        lang -> Language,
        reading -> Nullable<Text>,
        definition -> Nullable<Array<Nullable<Text>>>,
        tags -> Nullable<Array<Nullable<Text>>>,
        alt -> Nullable<Text>,
    }
}

diesel::joinable!(projection -> user (user));
diesel::joinable!(user_vocab -> user (user));
diesel::joinable!(user_vocab -> vocab (vocab));

diesel::allow_tables_to_appear_in_same_query!(embedding, projection, user, user_vocab, vocab,);
