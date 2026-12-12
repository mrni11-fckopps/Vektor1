#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{collections::HashMap, fs, path::PathBuf, time::{Duration, SystemTime, UNIX_EPOCH}};
use tauri::Manager;

fn dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let p = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    Ok(p)
}

#[tauri::command]
async fn load_state(app: tauri::AppHandle) -> Result<String, String> {
    Ok(fs::read_to_string(dir(&app)?.join("data.json")).unwrap_or_else(|_| "{}".into()))
}

#[tauri::command]
async fn save_state(app: tauri::AppHandle, json: String) -> Result<(), String> {
    let d = dir(&app)?;
    let f = d.join("data.json");
    if f.exists() {
        let b = d.join("backups");
        fs::create_dir_all(&b).ok();
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        fs::copy(&f, b.join(format!("data-{ts}.json"))).ok();
        if let Ok(rd) = fs::read_dir(&b) {
            let mut v: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
            v.sort();
            while v.len() > 10 { let p = v.remove(0); fs::remove_file(p).ok(); }
        }
    }
    let tmp = d.join("data.tmp");
    fs::write(&tmp, &json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &f).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_secret(name: String) -> Result<String, String> {
    let e = keyring::Entry::new("Vektor", &name).map_err(|e| e.to_string())?;
    Ok(e.get_password().unwrap_or_default())
}

#[tauri::command]
fn set_secret(name: String, value: String) -> Result<(), String> {
    let e = keyring::Entry::new("Vektor", &name).map_err(|e| e.to_string())?;
    if value.is_empty() { let _ = e.delete_credential(); Ok(()) }
    else { e.set_password(&value).map_err(|x| x.to_string()) }
}

#[tauri::command]
async fn http_json(url: String, headers: HashMap<String, String>, body: Option<String>) -> Result<String, String> {
    let c = reqwest::Client::builder().timeout(Duration::from_secs(180)).build().map_err(|e| e.to_string())?;
    let mut req = if body.is_some() { c.post(&url) } else { c.get(&url) };
    for (k, v) in headers { req = req.header(k, v); }
    if let Some(b) = body { req = req.body(b); }
    let r = req.send().await.map_err(|e| e.to_string())?;
    let st = r.status();
    let txt = r.text().await.map_err(|e| e.to_string())?;
    if !st.is_success() {
        return Err(format!("HTTP {}: {}", st.as_u16(), txt.chars().take(400).collect::<String>()));
    }
    Ok(txt)
}

#[tauri::command]
fn save_file(name: String, content: String) -> Result<bool, String> {
    match rfd::FileDialog::new().set_file_name(&name).save_file() {
        Some(p) => { fs::write(p, content).map_err(|e| e.to_string())?; Ok(true) }
        None => Ok(false),
    }
}

#[tauri::command]
fn open_file() -> Result<Option<String>, String> {
    match rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
        Some(p) => Ok(Some(fs::read_to_string(p).map_err(|e| e.to_string())?)),
        None => Ok(None),
    }
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> { opener::open_browser(url).map_err(|e| e.to_string()) }

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            load_state, save_state, get_secret, set_secret, http_json, save_file, open_file, open_url
        ])
        .run(tauri::generate_context!())
        .expect("Ошибка запуска ВЕКТОР");
}
