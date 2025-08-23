// src-tauri/src/main.rs 또는 orm.rs에서
use diesel::prelude::*;
use diesel::query_dsl::methods::FilterDsl;
use diesel::sqlite::SqliteConnection;
use diesel::r2d2::{ConnectionManager, Pool};

use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use std::env;
use tauri::command;
use tauri::AppHandle;
use std::fs;

use crate::schema::{words, definitions, examples};
// use crate::schema::words;

pub type DbPool = Pool<ConnectionManager<SqliteConnection>>;


pub fn create_pool(database_url: &str) -> Result<DbPool, String> {
    let manager = ConnectionManager::<SqliteConnection>::new(database_url);
    Pool::builder()
        .max_size(1)
        .build(manager)
        .map_err(|e| e.to_string())
}





// use crate::orm::{establish_connection, add_word, find_word, delete_word};
#[derive(Debug, Serialize, Deserialize, Queryable)]
pub struct Word {
    pub id: i32,
    pub english: String,
}

#[derive(Debug, Serialize, Deserialize, Queryable, Insertable, Clone )]
// #[diesel(table_name = definitions)]
pub struct Definition {
    pub id: i32,
    pub word_id: i32,
    pub meaning: String,
    pub word_type: String,
}

#[derive(Debug, Serialize, Deserialize, Queryable, Insertable )]
// #[diesel(table_name = examples)]
pub struct Example {
    pub id: i32,
    pub word_id: i32,
    pub sentence: String,
}

// #[derive(Insertable)]
// #[diesel(table_name = words)]
// pub struct NewWord<'a> {
//     pub english: &'a str,
//     // pub meaning: &'a str,
//     pub definitions: Vec<DefinitionInput>,
//     pub example: Option<&'a str>,
//     // pub word_type: Option<&'a str>,
// }
#[derive(Debug, Deserialize)]
pub struct  AddWordInput {
    pub english: String,
    pub definitions: Vec<DefinitionInput>,
    pub examples: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct  DefinitionInput {
    pub meaning: String,
    pub word_type: String,
}

#[derive(Debug, Serialize, Deserialize )]
pub struct WordWithDetails {
    pub id: i32,
    pub english: String,
    pub definitions: Vec<Definition>,
    pub examples: Vec<String>,
}


// DB 연결 함수
// fn establish_connection() -> SqliteConnection {
//     dotenv().ok();

//     let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
//     SqliteConnection::establish(&database_url)
//         .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
// }

fn establish_connection() -> Result<SqliteConnection, String> {
    dotenv().ok();

    let mut database_url = env::var("DATABASE_URL")
        .map_err(|_| "DATABASE_URL must be set".to_string())?;

    
    // 절대경로로 변환
    if !database_url.starts_with("/") {
        let base = std::env::current_dir()
            .map_err(|e| format!("현재 경로 확인 실패: {}", e))?;
        database_url = base.join(database_url).to_string_lossy().into();
    }

    let mut conn = SqliteConnection::establish(&database_url)
        .map_err(|e| e.to_string())?;

    
    // 🚨 SQLite는 기본적으로 FK 제약이 꺼져 있으므로 활성화
    diesel::sql_query("PRAGMA foreign_keys = ON;")
        .execute(&mut conn)
        .map_err(|e| e.to_string())?;

    Ok(conn)

    // let data_dir = app.path_resolver()
    //     .app_local_data_dir()
    //     .ok_or("로컬 데이터 디렉터리 찾기 실패".to_string())?;
    // if !data_dir.exists() {
    //     fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    // }
    // let db_path = data_dir.join("words.db");
    // let db_url = format!("sqlite://{}", db_path.to_str().unwrap_or(""));
    // SqliteConnection::establish(&db_url)
    //     .map_err(|e| format!("DB 연결 실패: {}", e))
}

// 단어 추가
pub fn add_word(
    conn: &mut SqliteConnection,
    input: AddWordInput
) -> Result<(), String> {
    use crate::schema::words::dsl::*;
    use crate::schema::definitions;
    use crate::schema::examples;

    println!("1");
    conn.immediate_transaction::<_, diesel::result::Error, _> (|conn| {
        diesel::insert_into(words)
            .values((english.eq(&input.english),))
            .execute(conn)?;

        println!("2");
        let word_id_val: i32  = words  
            .select(id)
            .order(id.desc())
            .first(conn)?;

        println!("3");
        for def in input.definitions {
            diesel::insert_into(definitions::table)
                .values((
                    definitions::word_id.eq(word_id_val),
                    definitions::meaning.eq(def.meaning),
                    definitions::word_type.eq(def.word_type),
                ))
                .execute(conn)?;
        }

        println!("4");
        for ex in input.examples {
            diesel::insert_into(examples::table)
                .values((
                    examples::word_id.eq(word_id_val),
                    examples::sentence.eq(ex),
                ))
                .execute(conn)?;
        }

        Ok(())
    })
    .map_err(|e| e.to_string())
}

// 실제 DB 처리 함수: 내부 로직
pub fn find_word( conn: &mut SqliteConnection, eng: &str) -> Result<Option<Word>, String> {
    // use crate::schema::words::dsl::*;
    use diesel::prelude::*;
    // use diesel::query_dsl::methods::FilterDsl;
    use crate::schema::words::dsl::{words, english as english_col};

        diesel::query_dsl::QueryDsl::filter(
    words,
            english_col.eq(eng))
        .first::<Word>(conn)
        .optional()
        .map_err(|e| e.to_string())
        // .filter(english.like(format!("%{}%", keyword)))
        // .load::<Word>(conn)?;
}

// 단어 삭제
pub fn delete_word(conn: &mut SqliteConnection, eng: &str) -> Result<usize, String> {
    use crate::schema::words::dsl::*;
    // use crate::schema::words::dsl as dsl_w;
    // use crate::schema::examples::dsl as dsl_e;
    // use crate::schema::definitions::dsl as dsl_d;

    /*  search by word_id*/
    // conn.immediate_transaction::<_, diesel::result::Error, _>( |conn| {
    //     let target_id: i32 = dsl_w::words
    //         .filter(dsl_w::english.eq(eng))
    //         .select(dsl_w::id)
    //         .first::<i32>(conn)?;

    //     /* delete Example */
    //     diesel::delete(dsl_e::examples.filter (dsl_e::word_id.eq(target_id)))
    //         .execute(conn)?;

    //     /* delete definition */
    //     diesel::delete(dsl_d::definitions.filter (dsl_d::word_id.eq(target_id)))
    //         .execute(conn)?;

    //     /* delete Word  */
    //     let result = diesel::delete(dsl_w::words.filter(dsl_w::word_id.eq(target_id)))
    //         .execute(conn)?;

    //     Ok(result)
    // })
    // .map_err(|e| e.to_string())

        let src = diesel::query_dsl::QueryDsl::filter(words, english.eq(eng));
    diesel::delete(src)
            .execute(conn)
            .map_err(|e| e.to_string())
}

// 단어 전체 조회
pub fn list_words(conn: &mut SqliteConnection) -> Result<Vec<Word>,
diesel::result::Error
> {
    println!("List Words");
    use crate::schema::words::dsl::*;
    words.order(id.asc()).load::<Word>(conn)
}

/******************/
/* ORM interfaces */
/******************/
// use crate::orm::{add_word, find_word, list_words, delete_word, establish_connection};
// use crate::orm::{AddWordInput, Word};

#[tauri::command]
pub fn add_word_cmd(
    // input: AddWordInput
        english: String,
    definitions: Vec<DefinitionInput>,
    examples: Vec<String>,
) -> Result<(), String> {

    let input = AddWordInput {
        english, definitions , examples };
    println!("🟢 add_word_cmd 시작: {:?}", input);  // [4]

    let mut conn  = establish_connection().map_err(|e| {
        println!("❌ DB 연결 실패: {}", e);
        e
    })?;

    // let eng = &english.clone();
    // let exam = &examples[0].clone();
    // let mean = &definitions[0].meaning.clone();
    // let tipe = &definitions[0].word_type;

    // println!("english:{:?}, definition::mean: {:?}, definition::type: {:?}, example:{:?}",
    //     eng, mean, tipe, exam);

    let res = add_word( &mut conn, input);
    println!("🟢 add_word_cmd 완료: {:?}", res);  // [5]

    res.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn find_word_cmd(keyword: String) -> Result<Vec<WordWithDetails>, String> {
    use crate::schema::words::dsl::*;
    let mut conn: SqliteConnection = establish_connection()?;

    use crate::schema::words::dsl::*;
    use crate::schema::definitions::dsl as dsl_def;
    use crate::schema::examples::dsl as dsl_ex;

    let word_list = 
         diesel::query_dsl::QueryDsl::filter(words, english.like(format!("%{}%",keyword)))
            .load::<Word>(&mut conn)
            .map_err(|e| e.to_string())?;

    let mut result : Vec<WordWithDetails> = Vec::new();

    for w in word_list {
        let defs = 
         diesel::query_dsl::QueryDsl::filter(
            dsl_def::definitions,
                dsl_def::word_id.eq(w.id))
            .load::<Definition>(&mut conn)
            .map_err(|e| e.to_string())?;

        let exs =
         diesel::query_dsl::QueryDsl::filter(
        dsl_ex::examples,
                dsl_ex::word_id.eq(w.id))
            .select(dsl_ex::sentence)
            .load::<String>(&mut conn)
            .map_err(|e| e.to_string())?;

        result.push(WordWithDetails {
            id: w.id,
            english: w.english,
            definitions: defs,
            examples: exs,
        });
    }

    Ok(result)
    // if keyword.is_empty() {
    //     words
    //         .load::<Word>(&mut conn)
    //         .map_err(|e| e.to_string())
    // } else {
    //     words
    //         .filter(english.like(format!("%{}%",keyword)))
    //         .load::<Word>(&mut conn)
    //         .map_err(|e| e.to_string())
    // }
}

#[tauri::command]
pub fn list_words_cmd() -> Result<Vec<Word>, String> {
    let mut conn = establish_connection()?;
    list_words(&mut conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_word_cmd(english: String) -> Result<(), String> {
    println!("🟢 delete_word_cmd 시작: {}", english); // [6]
    let mut conn = establish_connection().map_err(|e| {
        println!("❌ DB 연결 실패: {}", e);
        e
    })?;

    let res = delete_word(&mut conn, &english);
    println!("🟢 delete_word_cmd 완료: {:?}", res); // [7]
    res.map_err(|e| e.to_string())?;

    // let mut conn = establish_connection()?;
    // delete_word(&mut conn, &english).map_err(|e| e.to_string())?;
    Ok(())
}
