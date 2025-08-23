// @generated automatically by Diesel CLI.

diesel::table! {
    definitions (id) {
        id -> Integer,
        word_id -> Integer,
        meaning -> Text,
        word_type -> Text,
    }
}

diesel::table! {
    examples (id) {
        id -> Integer,
        word_id -> Integer,
        sentence -> Text,
    }
}

diesel::table! {
    words (id) {
        id -> Integer,
        english -> Text,
    }
}

diesel::joinable!(definitions -> words (word_id));
diesel::joinable!(examples -> words (word_id));

diesel::allow_tables_to_appear_in_same_query!(
    definitions,
    examples,
    words,
);
