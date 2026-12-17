//! German / English switch. Missing entries stay English.
use std::sync::atomic::{AtomicBool, Ordering};
static GERMAN: AtomicBool = AtomicBool::new(false);
fn file() -> Option<std::path::PathBuf> {
    dirs::data_local_dir().map(|d| d.join("RL Swapper").join("lang.txt"))
}
pub(crate) fn load() {
    let en = file().and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|s| s.trim() == "en");
    GERMAN.store(!en, Ordering::Relaxed);
}
pub(crate) fn german() -> bool {
    GERMAN.load(Ordering::Relaxed)
}
pub(crate) fn toggle() {
    let de = !german();
    GERMAN.store(de, Ordering::Relaxed);
    if let Some(f) = file() {
        let _ = f.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(f, if de { "de" } else { "en" });
    }
}
pub(crate) fn tr(s: &str) -> &str {
    if !german() {
        return s;
    }
    match s {
        "SWAP" => "TAUSCHEN",
        "STUDIO" => "STUDIO",
        "SYSTEM" => "SYSTEM",
        "COSMETICS" => "ITEMS",
        "GARAGE" => "GARAGE",
        "Add Sticker" => "Sticker hinzufügen",
        "Choose Image / Pack" => "Bild / Pack wählen",
        "More Tools +" => "Mehr Werkzeuge +",
        "Hide Tools" => "Werkzeuge zu",
        "Both Sides" => "Beide Seiten",
        "Stick It" => "Aufkleben",
        "Cancel" => "Abbrechen",
        "Undo Sticker" => "Sticker rückgängig",
        "Wrap Windows" => "Fenster bekleben",
        "Import Folder" => "Ordner laden",
        "Save Project" => "Projekt speichern",
        "Export Template" => "Vorlage speichern",
        "Reset Preview" => "Zurücksetzen",
        "This Car Only" => "Nur dieses Auto",
        "Apply" => "Anwenden",
        "Restore" => "Wiederherstellen",
        "Restore All" => "Alles wiederherstellen",
        "Saved" => "Gespeichert",
        "Size" => "Größe",
        "Rotate" => "Drehen",
        "DECALS" => "DECALS",
        "MAPS & SKY" => "MAPS & HIMMEL",
        "PROFILE" => "PROFIL",
        "HUD & TEXT" => "HUD & TEXT",
        "AUDIO" => "SOUND",
        "CONFIG" => "EINSTELLUNGEN",
        "LIBRARY" => "SAMMLUNG",
        "ACCOUNTS" => "KONTEN",
        "HUB" => "ÜBERSICHT",
        "DIR" => "ORDNER",
        "UNDO" => "ZURÜCK",
        "Reset" => "Zurücksetzen",
        "Car" => "Auto",
        "Preview" => "Vorschau",
        "Decal You Own" => "Dein Decal",
        "Color" => "Farbe",
        "Unpainted" => "Ohne Lack",
        "Default" => "Standard",
        "Category" => "Kategorie",
        "Packages" => "Pakete",
        "Refresh Icons" => "Bilder neu laden",
        "Swapped Only" => "Nur getauschte",
        "Clear" => "Leeren",
        "Item You Want" => "Das willst du",
        "Item You Own" => "Das hast du",
        "CHOOSE DIR" => "ORDNER WÄHLEN",
        "AUTO-FIND" => "AUTOMATISCH SUCHEN",
        "! COOKED FOLDER NOT FOUND" => "! SPIELORDNER NICHT GEFUNDEN",
        "! CLOSE ROCKET LEAGUE BEFORE APPLYING FILE CHANGES" => "! ERST ROCKET LEAGUE SCHLIESSEN, DANN ANWENDEN",
        _ => s,
    }
}
