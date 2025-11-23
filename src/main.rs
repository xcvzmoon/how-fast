use actix_web::middleware::Logger;
use actix_web::{App, HttpResponse, HttpServer, Responder, get, web};
use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Photo {
    id: u32,
    #[serde(rename = "albumId")]
    album_id: u32,
    title: String,
    url: String,
    #[serde(rename = "thumbnailUrl")]
    thumbnail_url: String,
}

fn init_db(conn: &Connection) {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS photos (
            album_id INTEGER,
            id INTEGER PRIMARY KEY,
            title TEXT,
            url TEXT,
            thumbnail_url TEXT
        )",
        [],
    )
    .expect("Failed to create table");
}

fn get_all_photos(conn: &Connection) -> Vec<Photo> {
    let mut stmt: rusqlite::Statement<'_> = conn
        .prepare("SELECT album_id, id, title, url, thumbnail_url FROM photos")
        .unwrap();
    let photo_iter: rusqlite::MappedRows<'_, _> = stmt
        .query_map([], |row: &rusqlite::Row<'_>| {
            Ok(Photo {
                album_id: row.get(0)?,
                id: row.get(1)?,
                title: row.get(2)?,
                url: row.get(3)?,
                thumbnail_url: row.get(4)?,
            })
        })
        .unwrap();
    photo_iter.filter_map(Result::ok).collect()
}

fn get_photo_by_id_db(conn: &Connection, id: u32) -> Option<Photo> {
    let mut stmt: rusqlite::Statement<'_> = conn
        .prepare("SELECT album_id, id, title, url, thumbnail_url FROM photos WHERE id = ?1")
        .unwrap();
    let mut rows: rusqlite::Rows<'_> = stmt.query(params![id]).unwrap();
    if let Some(row) = rows.next().unwrap() {
        Some(Photo {
            album_id: row.get(0).unwrap(),
            id: row.get(1).unwrap(),
            title: row.get(2).unwrap(),
            url: row.get(3).unwrap(),
            thumbnail_url: row.get(4).unwrap(),
        })
    } else {
        None
    }
}

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

#[get("/photos")]
async fn get_photos(db: web::Data<Mutex<Connection>>) -> impl Responder {
    let conn: std::sync::MutexGuard<'_, Connection> = db.lock().unwrap();
    let photos: Vec<Photo> = get_all_photos(&conn);
    HttpResponse::Ok().json(photos)
}

#[get("/photos/{id}")]
async fn get_photo_by_id(db: web::Data<Mutex<Connection>>, path: web::Path<u32>) -> impl Responder {
    let id = path.into_inner();
    let conn = db.lock().unwrap();
    match get_photo_by_id_db(&conn, id) {
        Some(photo) => HttpResponse::Ok().json(photo),
        None => HttpResponse::NotFound().body("Photo not found"),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    unsafe {
        std::env::set_var("RUST_LOG", "actix_web=info");
    }
    env_logger::init();
    let conn: Connection = Connection::open("sqlite.db").expect("Failed to open DB");
    init_db(&conn);
    let db_data: web::Data<Mutex<Connection>> = web::Data::new(Mutex::new(conn));
    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .app_data(db_data.clone())
            .service(hello)
            .service(get_photos)
            .service(get_photo_by_id)
    })
    .bind(("127.0.0.1", 3000))?
    .run()
    .await
}
