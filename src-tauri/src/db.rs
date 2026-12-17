use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension};
use tauri::{AppHandle, Manager};

use crate::models::{Emulator, EmulatorDraft, EmulatorOptions, Game, GameDraft};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS emulators (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    exe_path TEXT NOT NULL,
    arguments_template TEXT NOT NULL,
    working_dir TEXT,
    platform TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    profile_id TEXT NOT NULL DEFAULT '',
    options_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE IF NOT EXISTS games (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    platform TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL,
    exe_path TEXT,
    rom_path TEXT,
    emulator_id TEXT,
    arguments TEXT,
    working_dir TEXT,
    cover_path TEXT,
    favorite INTEGER NOT NULL DEFAULT 0,
    last_played_at TEXT,
    play_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    FOREIGN KEY (emulator_id) REFERENCES emulators(id)
);
";

const GAME_COLUMNS: &str = "id, title, platform, kind, exe_path, rom_path, emulator_id, arguments, working_dir, cover_path, favorite, last_played_at, play_count, created_at";

const EMULATOR_COLUMNS: &str = "id, name, exe_path, arguments_template, working_dir, platform, created_at, profile_id, options_json";

pub struct Db {
    pub conn: Mutex<Connection>,
}

pub fn open(app: &AppHandle) -> Result<Db, String> {
    let dir = app_dir(app)?;
    fs::create_dir_all(dir.join("covers")).map_err(|_| "Não foi possível criar a pasta de capas.".to_string())?;
    let conn = Connection::open(dir.join("library.db"))
        .map_err(|_| "Não foi possível abrir a biblioteca.".to_string())?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(db_err)?;
    conn.execute_batch(SCHEMA).map_err(db_err)?;
    migrate(&conn)?;
    Ok(Db {
        conn: Mutex::new(conn),
    })
}

pub fn lock(db: &Db) -> Result<MutexGuard<'_, Connection>, String> {
    db.conn
        .lock()
        .map_err(|_| "A biblioteca está ocupada.".to_string())
}

pub fn list_games(conn: &Connection) -> Result<Vec<Game>, String> {
    let sql = format!("SELECT {GAME_COLUMNS} FROM games ORDER BY title COLLATE NOCASE");
    let mut statement = conn.prepare(&sql).map_err(db_err)?;
    let games = statement
        .query_map([], map_game)
        .map_err(db_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_err)?;
    Ok(games)
}

pub fn game(conn: &Connection, id: &str) -> Result<Game, String> {
    let sql = format!("SELECT {GAME_COLUMNS} FROM games WHERE id = ?1");
    conn.query_row(&sql, params![id], map_game)
        .optional()
        .map_err(db_err)?
        .ok_or_else(|| "Jogo não encontrado.".to_string())
}

pub fn insert_games(conn: &mut Connection, rows: &[(String, GameDraft)], created_at: &str) -> Result<(), String> {
    if rows.is_empty() {
        return Ok(());
    }
    let tx = conn.transaction().map_err(db_err)?;
    for (id, draft) in rows {
        insert_game(&tx, id, draft, None, created_at)?;
    }
    tx.commit().map_err(db_err)?;
    Ok(())
}

pub fn insert_game(conn: &Connection, id: &str, draft: &GameDraft, cover_path: Option<&str>, created_at: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO games (
            id, title, platform, kind, exe_path, rom_path, emulator_id, arguments,
            working_dir, cover_path, favorite, last_played_at, play_count, created_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, NULL, 0, ?12)",
        params![
            id,
            draft.title,
            draft.platform,
            draft.kind,
            draft.exe_path,
            draft.rom_path,
            draft.emulator_id,
            draft.arguments,
            draft.working_dir,
            cover_path,
            if draft.favorite { 1 } else { 0 },
            created_at,
        ],
    )
    .map_err(db_err)?;
    Ok(())
}

pub fn update_game(conn: &Connection, id: &str, draft: &GameDraft, cover_path: Option<&str>) -> Result<(), String> {
    let changed = conn
        .execute(
            "UPDATE games SET
                title = ?1,
                platform = ?2,
                kind = ?3,
                exe_path = ?4,
                rom_path = ?5,
                emulator_id = ?6,
                arguments = ?7,
                working_dir = ?8,
                cover_path = ?9,
                favorite = ?10
             WHERE id = ?11",
            params![
                draft.title,
                draft.platform,
                draft.kind,
                draft.exe_path,
                draft.rom_path,
                draft.emulator_id,
                draft.arguments,
                draft.working_dir,
                cover_path,
                if draft.favorite { 1 } else { 0 },
                id,
            ],
        )
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Jogo não encontrado.".into());
    }
    Ok(())
}

pub fn delete_game(conn: &Connection, id: &str) -> Result<(), String> {
    let changed = conn
        .execute("DELETE FROM games WHERE id = ?1", params![id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Jogo não encontrado.".into());
    }
    Ok(())
}

pub fn mark_played(conn: &Connection, id: &str, played_at: &str) -> Result<(), String> {
    let changed = conn
        .execute(
            "UPDATE games SET play_count = play_count + 1, last_played_at = ?1 WHERE id = ?2",
            params![played_at, id],
        )
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Jogo não encontrado.".into());
    }
    Ok(())
}

pub fn list_emulators(conn: &Connection) -> Result<Vec<Emulator>, String> {
    let sql = format!("SELECT {EMULATOR_COLUMNS} FROM emulators ORDER BY name COLLATE NOCASE");
    let mut statement = conn.prepare(&sql).map_err(db_err)?;
    let emulators = statement
        .query_map([], map_emulator)
        .map_err(db_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_err)?;
    Ok(emulators)
}

pub fn emulator(conn: &Connection, id: &str) -> Result<Emulator, String> {
    let sql = format!("SELECT {EMULATOR_COLUMNS} FROM emulators WHERE id = ?1");
    conn.query_row(&sql, params![id], map_emulator)
        .optional()
        .map_err(db_err)?
        .ok_or_else(|| "Emulador não encontrado.".to_string())
}

pub fn emulator_exists(conn: &Connection, id: &str) -> Result<bool, String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM emulators WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .map_err(db_err)?;
    Ok(count > 0)
}

pub fn games_using_emulator(conn: &Connection, id: &str) -> Result<i64, String> {
    conn.query_row(
        "SELECT COUNT(*) FROM games WHERE emulator_id = ?1",
        params![id],
        |row| row.get(0),
    )
    .map_err(db_err)
}

pub fn games_missing_cover(conn: &Connection, emulator_id: &str) -> Result<Vec<Game>, String> {
    let sql = format!(
        "SELECT {GAME_COLUMNS} FROM games
         WHERE emulator_id = ?1 AND (cover_path IS NULL OR trim(cover_path) = '')
         ORDER BY title COLLATE NOCASE"
    );
    let mut statement = conn.prepare(&sql).map_err(db_err)?;
    let games = statement
        .query_map(params![emulator_id], map_game)
        .map_err(db_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_err)?;
    Ok(games)
}

pub fn count_games_with_cover(conn: &Connection, emulator_id: &str) -> Result<u32, String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM games
             WHERE emulator_id = ?1 AND cover_path IS NOT NULL AND trim(cover_path) != ''",
            params![emulator_id],
            |row| row.get(0),
        )
        .map_err(db_err)?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

pub fn set_cover_path(conn: &Connection, id: &str, path: &str) -> Result<bool, String> {
    let changed = conn
        .execute(
            "UPDATE games SET cover_path = ?1
             WHERE id = ?2 AND (cover_path IS NULL OR trim(cover_path) = '')",
            params![path, id],
        )
        .map_err(db_err)?;
    Ok(changed > 0)
}

pub fn insert_emulator(conn: &Connection, id: &str, draft: &EmulatorDraft, created_at: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO emulators (
            id, name, exe_path, arguments_template, working_dir, platform, created_at, profile_id, options_json
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            draft.name,
            draft.exe_path,
            draft.arguments_template,
            draft.working_dir,
            draft.platform,
            created_at,
            draft.profile_id,
            options_json(&draft.options)?,
        ],
    )
    .map_err(db_err)?;
    Ok(())
}

pub fn update_emulator(conn: &Connection, id: &str, draft: &EmulatorDraft) -> Result<(), String> {
    let changed = conn
        .execute(
            "UPDATE emulators SET
                name = ?1,
                exe_path = ?2,
                arguments_template = ?3,
                working_dir = ?4,
                platform = ?5,
                profile_id = ?6,
                options_json = ?7
             WHERE id = ?8",
            params![
                draft.name,
                draft.exe_path,
                draft.arguments_template,
                draft.working_dir,
                draft.platform,
                draft.profile_id,
                options_json(&draft.options)?,
                id,
            ],
        )
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Emulador não encontrado.".into());
    }
    Ok(())
}

pub fn delete_emulator(conn: &Connection, id: &str) -> Result<(), String> {
    let changed = conn
        .execute("DELETE FROM emulators WHERE id = ?1", params![id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Emulador não encontrado.".into());
    }
    Ok(())
}

pub fn store_cover(
    app: &AppHandle,
    game_id: &str,
    source: Option<&str>,
    previous: Option<&str>,
) -> Result<Option<String>, String> {
    let source = source.map(str::trim).filter(|value| !value.is_empty());
    let Some(source) = source else {
        if let Some(previous) = previous {
            discard_cover(app, previous);
        }
        return Ok(None);
    };

    let source_path = PathBuf::from(source);
    if let Some(previous) = previous {
        if PathBuf::from(previous) == source_path {
            return Ok(Some(previous.to_string()));
        }
    }
    if !source_path.is_file() {
        return Err("A capa não foi encontrada.".into());
    }

    let dest = covers_dir(app)?.join(format!("{game_id}.{}", image_ext(&source_path)));
    if source_path != dest {
        fs::copy(&source_path, &dest).map_err(|_| "Não foi possível copiar a capa.".to_string())?;
    }
    if let Some(previous) = previous {
        let previous_path = PathBuf::from(previous);
        if previous_path != dest {
            discard_cover(app, previous);
        }
    }
    Ok(Some(dest.to_string_lossy().into_owned()))
}

pub fn discard_cover(app: &AppHandle, path: &str) {
    let path = PathBuf::from(path);
    let Ok(covers) = covers_dir(app) else {
        return;
    };
    let Ok(path) = path.canonicalize() else {
        return;
    };
    let Ok(covers) = covers.canonicalize() else {
        return;
    };
    if path.starts_with(covers) {
        let _ = fs::remove_file(path);
    }
}

fn covers_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app_dir(app)?.join("covers");
    fs::create_dir_all(&dir).map_err(|_| "Não foi possível criar a pasta de capas.".to_string())?;
    Ok(dir)
}

pub(crate) fn app_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|_| "Não foi possível abrir a pasta de dados.".to_string())
}

fn image_ext(path: &Path) -> String {
    let ext = path.extension().and_then(|value| value.to_str()).unwrap_or("img");
    let clean: String = ext
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .take(5)
        .collect();
    if clean.is_empty() {
        "img".into()
    } else {
        clean.to_ascii_lowercase()
    }
}

fn map_game(row: &rusqlite::Row<'_>) -> rusqlite::Result<Game> {
    let favorite: i64 = row.get(10)?;
    Ok(Game {
        id: row.get(0)?,
        title: row.get(1)?,
        platform: row.get(2)?,
        kind: row.get(3)?,
        exe_path: row.get(4)?,
        rom_path: row.get(5)?,
        emulator_id: row.get(6)?,
        arguments: row.get(7)?,
        working_dir: row.get(8)?,
        cover_path: row.get(9)?,
        favorite: favorite != 0,
        last_played_at: row.get(11)?,
        play_count: row.get(12)?,
        created_at: row.get(13)?,
    })
}

fn map_emulator(row: &rusqlite::Row<'_>) -> rusqlite::Result<Emulator> {
    let options_json: String = row.get(8)?;
    Ok(Emulator {
        id: row.get(0)?,
        name: row.get(1)?,
        exe_path: row.get(2)?,
        arguments_template: row.get(3)?,
        working_dir: row.get(4)?,
        platform: row.get(5)?,
        created_at: row.get(6)?,
        profile_id: row.get(7)?,
        options: parse_options(&options_json),
    })
}

fn migrate(conn: &Connection) -> Result<(), String> {
    ensure_column(conn, "emulators", "profile_id", "profile_id TEXT NOT NULL DEFAULT ''")?;
    ensure_column(conn, "emulators", "options_json", "options_json TEXT NOT NULL DEFAULT '{}'")
}

fn ensure_column(conn: &Connection, table: &str, name: &str, definition: &str) -> Result<(), String> {
    if column_names(conn, table)?.iter().any(|column| column == name) {
        return Ok(());
    }
    conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {definition}"), [])
        .map_err(db_err)?;
    Ok(())
}

fn column_names(conn: &Connection, table: &str) -> Result<Vec<String>, String> {
    let mut statement = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(db_err)?;
    let names = statement
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(db_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_err)?;
    Ok(names)
}

fn options_json(options: &EmulatorOptions) -> Result<String, String> {
    serde_json::to_string(options).map_err(|_| "Não foi possível guardar as opções.".to_string())
}

fn parse_options(raw: &str) -> EmulatorOptions {
    if raw.trim().is_empty() {
        return crate::models::EmulatorOptions::default();
    }
    serde_json::from_str(raw).unwrap_or_default()
}

fn db_err(error: rusqlite::Error) -> String {
    format!("Falha na biblioteca: {error}")
}
