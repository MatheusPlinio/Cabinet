use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, FilePath};

const ROM_EXTENSIONS: &[&str] = &[
    "iso", "bin", "cue", "chd", "zip", "7z", "rvz", "wbfs", "gcm", "nsp", "xci", "cia", "3ds", "cci",
    "gba", "gbc", "gb", "nds", "sfc", "smc", "nes", "n64", "z64", "v64", "md", "gen", "sms", "pce",
    "cdi", "gdi", "wad", "wux", "cso", "xex", "zar",
];

#[tauri::command]
pub async fn pick_path(app: AppHandle, kind: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || pick_blocking(app, kind))
        .await
        .map_err(|_| "O seletor de arquivo falhou.".to_string())?
}

fn pick_blocking(app: AppHandle, kind: String) -> Result<Option<String>, String> {
    let mut dialog = app.dialog().file();
    let folder = match kind.as_str() {
        "directory" => {
            dialog = dialog.set_title("Escolher pasta");
            true
        }
        "executable" => {
            dialog = dialog
                .set_title("Escolher executável")
                .add_filter("Executável", &["exe"])
                .add_filter("Todos os arquivos", &["*"]);
            false
        }
        "image" => {
            dialog = dialog
                .set_title("Escolher capa")
                .add_filter("Imagem", &["png", "jpg", "jpeg", "webp"]);
            false
        }
        "rom" => {
            dialog = dialog
                .set_title("Escolher ROM ou ISO")
                .add_filter("ROM ou ISO", ROM_EXTENSIONS)
                .add_filter("Todos os arquivos", &["*"]);
            false
        }
        "core" => {
            dialog = dialog
                .set_title("Escolher núcleo")
                .add_filter("Núcleo", &["dll"])
                .add_filter("Todos os arquivos", &["*"]);
            false
        }
        "bios" => {
            dialog = dialog
                .set_title("Escolher BIOS")
                .add_filter("BIOS", &["bin", "rom"])
                .add_filter("Todos os arquivos", &["*"]);
            false
        }
        _ => return Err("Tipo de arquivo desconhecido.".into()),
    };

    let picked = if folder {
        dialog.blocking_pick_folder()
    } else {
        dialog.blocking_pick_file()
    };
    match picked {
        Some(path) => Ok(Some(file_path_to_string(path)?)),
        None => Ok(None),
    }
}

fn file_path_to_string(path: FilePath) -> Result<String, String> {
    path.simplified()
        .into_path()
        .map(|path| path.to_string_lossy().into_owned())
        .map_err(|_| "Não foi possível ler o caminho.".to_string())
}
