// Angebots-Assistent – Backend
// Dateizugriff für Datenkern, Handy-Eingang und Sicherung, PDF direkt speichern
// und Lieferschein-Texterkennung über die Windows-eigene OCR (ohne Internet).

use std::path::{Path, PathBuf};

fn err<E: std::fmt::Display>(was: &str) -> impl Fn(E) -> String + '_ {
    move |e| format!("{was}: {e}")
}

/// Dateinamen (nur Dateien) in einem Ordner
#[tauri::command]
fn list_dir(dir: String) -> Result<Vec<String>, String> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(&dir).map_err(err("Ordner nicht lesbar"))? {
        let e = e.map_err(err("Ordner nicht lesbar"))?;
        if e.file_type().map(|t| t.is_file()).unwrap_or(false) {
            v.push(e.file_name().to_string_lossy().to_string());
        }
    }
    v.sort();
    Ok(v)
}

#[tauri::command]
fn path_exists(path: String) -> bool {
    Path::new(&path).exists()
}

#[tauri::command]
fn read_text(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(err("Datei nicht lesbar"))
}

/// Schreibt sicher: erst in .tmp, dann umbenennen (keine halben Dateien bei Absturz)
#[tauri::command]
fn write_text(path: String, data: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(err("Ordner konnte nicht angelegt werden"))?;
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, data.as_bytes()).map_err(err("Speichern fehlgeschlagen"))?;
    std::fs::rename(&tmp, &p).map_err(err("Speichern fehlgeschlagen"))
}

/// Bild (Base64) sicher als Datei schreiben
#[tauri::command]
fn write_b64(path: String, data: String) -> Result<(), String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.as_bytes()).map_err(err("Bild ungültig"))?;
    let p = PathBuf::from(&path);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(err("Ordner konnte nicht angelegt werden"))?;
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, &bytes).map_err(err("Bild speichern fehlgeschlagen"))?;
    std::fs::rename(&tmp, &p).map_err(err("Bild speichern fehlgeschlagen"))
}

/// Bild als Base64 lesen
#[tauri::command]
fn read_b64(path: String) -> Result<String, String> {
    use base64::Engine;
    let b = std::fs::read(&path).map_err(err("Bild nicht lesbar"))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(b))
}

#[tauri::command]
fn make_dir(path: String) -> Result<(), String> {
    std::fs::create_dir_all(&path).map_err(err("Ordner konnte nicht angelegt werden"))
}

/// Verschiebt eine Datei in einen Ordner (legt ihn an; vorhandene Datei bekommt Zusatz)
#[tauri::command]
fn move_file(from: String, to_dir: String) -> Result<(), String> {
    let src = PathBuf::from(&from);
    std::fs::create_dir_all(&to_dir).map_err(err("Ordner konnte nicht angelegt werden"))?;
    let name = src.file_name().ok_or("Ungültiger Dateiname")?.to_string_lossy().to_string();
    let mut dst = Path::new(&to_dir).join(&name);
    let mut n = 1;
    while dst.exists() {
        dst = Path::new(&to_dir).join(format!("{n}_{name}"));
        n += 1;
    }
    if std::fs::rename(&src, &dst).is_err() {
        std::fs::copy(&src, &dst).map_err(err("Verschieben fehlgeschlagen"))?;
        std::fs::remove_file(&src).map_err(err("Verschieben fehlgeschlagen"))?;
    }
    Ok(())
}

#[tauri::command]
fn copy_file(from: String, to: String) -> Result<(), String> {
    if let Some(d) = Path::new(&to).parent() {
        std::fs::create_dir_all(d).map_err(err("Ordner konnte nicht angelegt werden"))?;
    }
    std::fs::copy(&from, &to).map(|_| ()).map_err(err("Kopieren fehlgeschlagen"))
}

/// Löscht nur alte Sicherungsdateien (.json im Ordner „sicherung“ oder „Angebots-Assistent_Sicherung_…“) – nie etwas anderes
#[tauri::command]
fn remove_backup(path: String) -> Result<(), String> {
    let p = Path::new(&path);
    let ok_dir = p.ancestors().skip(1).any(|d| d.file_name().map(|n| n.to_string_lossy().to_lowercase() == "sicherung").unwrap_or(false))
        || p.file_name().map(|n| n.to_string_lossy().starts_with("Angebots-Assistent_Sicherung_")).unwrap_or(false);
    let ok_ext = path.to_lowercase().ends_with(".json");
    if !ok_dir || !ok_ext {
        return Err("Nur alte Sicherungen dürfen gelöscht werden.".into());
    }
    std::fs::remove_file(p).map_err(err("Löschen fehlgeschlagen"))
}

/// Entfernt nur Sperrdateien (*.lock im Ordner „_lock“)
#[tauri::command]
fn remove_lock(path: String) -> Result<(), String> {
    let p = Path::new(&path);
    let ok = path.to_lowercase().ends_with(".lock")
        && p.parent().and_then(|d| d.file_name()).map(|n| n.to_string_lossy() == "_lock").unwrap_or(false);
    if !ok { return Err("Nur Sperrdateien dürfen entfernt werden.".into()); }
    if p.exists() { std::fs::remove_file(p).map_err(err("Entfernen fehlgeschlagen"))?; }
    Ok(())
}

/// Öffnet eine Datei oder einen Ordner mit dem Standardprogramm (Explorer, PDF-Anzeige …)
#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer")
            .arg(&path)
            .creation_flags(0x08000000)
            .spawn()
            .map(|_| ())
            .map_err(err("Öffnen fehlgeschlagen"))
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open").arg(&path).spawn().map(|_| ()).map_err(err("Öffnen fehlgeschlagen"))
    }
}

// ------------------------------------------------------------------ Texterkennung (OCR)

#[cfg(windows)]
fn ocr_bytes(bytes: Vec<u8>) -> Result<String, String> {
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};
    let e = |e: windows::core::Error| format!("Texterkennung: {}", e.message());
    let stream = InMemoryRandomAccessStream::new().map_err(e)?;
    let w = DataWriter::CreateDataWriter(&stream).map_err(e)?;
    w.WriteBytes(&bytes).map_err(e)?;
    w.StoreAsync().map_err(e)?.join().map_err(e)?;
    w.FlushAsync().map_err(e)?.join().map_err(e)?;
    w.DetachStream().map_err(e)?;
    stream.Seek(0).map_err(e)?;
    let dec = BitmapDecoder::CreateAsync(&stream).map_err(e)?.join().map_err(e)?;
    let bmp = dec.GetSoftwareBitmapAsync().map_err(e)?.join().map_err(e)?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|_| "Keine Windows-Sprache für die Texterkennung installiert".to_string())?;
    let res = engine.RecognizeAsync(&bmp).map_err(e)?.join().map_err(e)?;
    let lines = res.Lines().map_err(e)?;
    let mut out = String::new();
    for i in 0..lines.Size().map_err(e)? {
        out.push_str(&lines.GetAt(i).map_err(e)?.Text().map_err(e)?.to_string());
        out.push('\n');
    }
    Ok(out)
}

#[cfg(not(windows))]
fn ocr_bytes(_bytes: Vec<u8>) -> Result<String, String> {
    Err("Texterkennung gibt es nur unter Windows".into())
}

#[tauri::command]
async fn ocr_image(data_url: String) -> Result<String, String> {
    use base64::Engine;
    let b64 = data_url.split(',').nth(1).ok_or("Ungültiges Bild")?.to_string();
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).map_err(err("Ungültiges Bild"))?;
    tauri::async_runtime::spawn_blocking(move || ocr_bytes(bytes)).await.map_err(err("Texterkennung"))?
}

// ------------------------------------------------------------------ PDF direkt speichern

/// Speichert die aktuelle Druckansicht (@media print) als PDF – über WebView2 PrintToPdf
#[tauri::command]
async fn save_pdf(window: tauri::WebviewWindow, path: String) -> Result<(), String> {
    if let Some(d) = Path::new(&path).parent() {
        std::fs::create_dir_all(d).map_err(err("Ordner konnte nicht angelegt werden"))?;
    }
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
    #[cfg(windows)]
    {
        let p = path.clone();
        let tx2 = tx.clone();
        window
            .with_webview(move |wv| {
                if let Err(e) = unsafe { pdf_windows(wv, &p, tx2.clone()) } {
                    let _ = tx2.send(Err(e));
                }
            })
            .map_err(err("PDF"))?;
    }
    #[cfg(not(windows))]
    {
        let _ = &window;
        let _ = tx.send(Err("PDF-Speichern gibt es nur unter Windows".into()));
    }
    tauri::async_runtime::spawn_blocking(move || {
        rx.recv_timeout(std::time::Duration::from_secs(60)).unwrap_or(Err("PDF: Zeitüberschreitung".into()))
    })
    .await
    .map_err(err("PDF"))?
}

#[cfg(windows)]
unsafe fn pdf_windows(
    wv: tauri::webview::PlatformWebview,
    path: &str,
    tx: std::sync::mpsc::Sender<Result<(), String>>,
) -> Result<(), String> {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::PrintToPdfCompletedHandler;
    use windows::core::{Interface, HSTRING};
    let e = |e: windows::core::Error| format!("PDF: {}", e.message());
    let core = wv.controller().CoreWebView2().map_err(e)?;
    let core7: ICoreWebView2_7 = core.cast().map_err(e)?;
    let env6: ICoreWebView2Environment6 = wv.environment().cast().map_err(e)?;
    let set = env6.CreatePrintSettings().map_err(e)?;
    set.SetShouldPrintBackgrounds(true).map_err(e)?;
    set.SetShouldPrintHeaderAndFooter(false).map_err(e)?;
    set.SetMarginTop(0.0).map_err(e)?;
    set.SetMarginBottom(0.0).map_err(e)?;
    set.SetMarginLeft(0.0).map_err(e)?;
    set.SetMarginRight(0.0).map_err(e)?;
    set.SetPageWidth(8.27).map_err(e)?;
    set.SetPageHeight(11.69).map_err(e)?;
    let handler = PrintToPdfCompletedHandler::create(Box::new(move |hr, ok| {
        let _ = tx.send(if hr.is_ok() && ok { Ok(()) } else { Err("PDF konnte nicht gespeichert werden (Datei geöffnet?)".into()) });
        Ok(())
    }));
    core7.PrintToPdf(&HSTRING::from(path), &set, &handler).map_err(e)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            list_dir, path_exists, read_text, write_text, make_dir, move_file, copy_file,
            remove_backup, remove_lock, open_path, ocr_image, save_pdf, write_b64, read_b64
        ])
        .run(tauri::generate_context!())
        .expect("Fehler beim Starten des Angebots-Assistenten");
}
