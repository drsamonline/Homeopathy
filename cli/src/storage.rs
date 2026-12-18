use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::json::{parse_json, JsonValue};
use crate::model::{ClinicalNote, PatientCase};
use crate::system_ops::StudioEnv;

const NOTES_FILE: &str = "clinical_notes.json";
const CASES_FILE: &str = "patient_cases.json";
const SETTINGS_FILE: &str = "studio_settings.json";

pub fn notes_path(env: &dyn StudioEnv) -> PathBuf {
    env.data_dir().join(NOTES_FILE)
}

pub fn cases_path(env: &dyn StudioEnv) -> PathBuf {
    env.data_dir().join(CASES_FILE)
}

pub fn load_notes(env: &dyn StudioEnv) -> Result<Vec<ClinicalNote>, String> {
    let path = notes_path(env);
    if !path.is_file() {
        return Ok(default_notes(&env.today_iso()));
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    let val = parse_json(&raw).map_err(|e| format!("Invalid notes JSON: {e}"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| "clinical_notes.json must be a JSON array".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if item.as_object().is_none() {
            continue;
        }
        out.push(ClinicalNote {
            id: item.get_str("id"),
            title: item.get_str("title"),
            date: item.get_str("date"),
            category: item.get_str("category"),
            content: item.get_str("content").replace("\r\n", "\n"),
        });
    }
    Ok(out)
}

pub fn save_notes(env: &dyn StudioEnv, notes: &[ClinicalNote]) -> Result<PathBuf, String> {
    let path = notes_path(env);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
    }
    let arr = JsonValue::Array(notes.iter().map(|n| n.to_json()).collect());
    fs::write(&path, arr.to_pretty_string() + "\n")
        .map_err(|e| format!("Failed writing {}: {e}", path.display()))?;
    Ok(path)
}

pub fn add_note(
    env: &dyn StudioEnv,
    title: &str,
    category: &str,
    content: &str,
) -> Result<ClinicalNote, String> {
    let mut notes = load_notes(env)?;
    let clean_content = content.trim().replace("\r\n", "\n");
    if clean_content.is_empty() {
        return Err("Note content cannot be empty.".into());
    }
    let clean_title = if title.trim().is_empty() {
        "Clinical Consultation"
    } else {
        title.trim()
    };
    let clean_cat = if category.trim().is_empty() {
        "General"
    } else {
        category.trim()
    };

    let existing_ids: BTreeSet<String> = notes.iter().map(|n| n.id.clone()).collect();
    let base_ts = env.unix_millis();
    let mut id = format!("note-{base_ts}");
    let mut bump = 1u32;
    while existing_ids.contains(&id) {
        id = format!("note-{base_ts}-{bump}");
        bump += 1;
    }

    let note = ClinicalNote {
        id,
        title: clean_title.to_string(),
        date: env.today_iso(),
        category: clean_cat.to_string(),
        content: clean_content,
    };
    notes.insert(0, note.clone());
    save_notes(env, &notes)?;
    Ok(note)
}

pub fn delete_note(env: &dyn StudioEnv, id: &str) -> Result<bool, String> {
    let mut notes = load_notes(env)?;
    let before = notes.len();
    notes.retain(|n| n.id != id);
    if notes.len() == before {
        return Ok(false);
    }
    save_notes(env, &notes)?;
    Ok(true)
}

pub fn dedupe_notes(env: &dyn StudioEnv) -> Result<(usize, usize), String> {
    let notes = load_notes(env)?;
    let before = notes.len();
    let mut seen: BTreeSet<(String, String, String)> = BTreeSet::new();
    let mut unique = Vec::with_capacity(before);
    for n in notes {
        let key = (
            n.title.trim().to_ascii_lowercase(),
            n.category.trim().to_ascii_lowercase(),
            n.content.trim().replace("\r\n", "\n"),
        );
        if seen.insert(key) {
            unique.push(n);
        }
    }
    let removed = before.saturating_sub(unique.len());
    if removed > 0 {
        save_notes(env, &unique)?;
    }
    Ok((removed, unique.len()))
}

pub fn load_cases(env: &dyn StudioEnv) -> Result<Vec<PatientCase>, String> {
    let path = cases_path(env);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    parse_cases_json(&raw)
}

pub fn parse_cases_json(raw: &str) -> Result<Vec<PatientCase>, String> {
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    let val = parse_json(raw).map_err(|e| format!("Invalid cases JSON: {e}"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| "patient_cases.json must be a JSON array".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(case) = PatientCase::from_json(item) {
            out.push(case);
        }
    }
    Ok(out)
}

pub fn save_cases(env: &dyn StudioEnv, cases: &[PatientCase]) -> Result<PathBuf, String> {
    let path = cases_path(env);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
    }
    let arr = JsonValue::Array(cases.iter().map(|c| c.to_json()).collect());
    fs::write(&path, arr.to_pretty_string() + "\n")
        .map_err(|e| format!("Failed writing {}: {e}", path.display()))?;
    Ok(path)
}

pub fn add_case(env: &dyn StudioEnv, mut case: PatientCase) -> Result<PatientCase, String> {
    if case.patient_name.trim().is_empty() {
        return Err("Patient name is required.".into());
    }
    let mut cases = load_cases(env)?;
    let existing: BTreeSet<String> = cases.iter().map(|c| c.id.clone()).collect();
    if case.id.trim().is_empty() || existing.contains(&case.id) {
        let base_ts = env.unix_millis();
        let mut id = format!("CASE-{base_ts}");
        let mut bump = 1u32;
        while existing.contains(&id) {
            id = format!("CASE-{base_ts}-{bump}");
            bump += 1;
        }
        case.id = id;
    }
    if case.consultation_date.trim().is_empty() {
        case.consultation_date = env.today_iso();
    }
    if case.status.trim().is_empty() {
        case.status = "Active - Evaluation".into();
    }
    cases.insert(0, case.clone());
    save_cases(env, &cases)?;
    Ok(case)
}

pub fn delete_case(env: &dyn StudioEnv, id: &str) -> Result<bool, String> {
    let mut cases = load_cases(env)?;
    let before = cases.len();
    cases.retain(|c| c.id != id);
    if cases.len() == before {
        return Ok(false);
    }
    save_cases(env, &cases)?;
    Ok(true)
}

pub fn backup_cases(env: &dyn StudioEnv, dest: &Path) -> Result<(usize, PathBuf), String> {
    let cases = load_cases(env)?;
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
        }
    }
    let arr = JsonValue::Array(cases.iter().map(|c| c.to_json()).collect());
    fs::write(dest, arr.to_pretty_string() + "\n")
        .map_err(|e| format!("Failed writing backup {}: {e}", dest.display()))?;
    Ok((cases.len(), dest.to_path_buf()))
}

pub fn restore_cases(env: &dyn StudioEnv, src: &Path) -> Result<usize, String> {
    let raw = fs::read_to_string(src).map_err(|e| format!("Failed reading {}: {e}", src.display()))?;
    let imported = parse_cases_json(&raw)?;
    let count = imported.len();
    save_cases(env, &imported)?;
    Ok(count)
}

pub fn update_note(
    env: &dyn StudioEnv,
    id: &str,
    title: &str,
    category: &str,
    content: &str,
) -> Result<Option<ClinicalNote>, String> {
    let clean_content = content.trim().replace("\r\n", "\n");
    if clean_content.is_empty() {
        return Err("Note content cannot be empty.".into());
    }
    let mut notes = load_notes(env)?;
    let mut found = None;
    for n in &mut notes {
        if n.id == id {
            n.title = if title.trim().is_empty() { "Clinical Consultation".into() } else { title.trim().to_string() };
            n.category = if category.trim().is_empty() { "General".into() } else { category.trim().to_string() };
            n.content = clean_content.clone();
            found = Some(n.clone());
            break;
        }
    }
    if found.is_some() {
        save_notes(env, &notes)?;
    }
    Ok(found)
}

pub fn upsert_case(env: &dyn StudioEnv, mut case: PatientCase) -> Result<PatientCase, String> {
    if case.patient_name.trim().is_empty() {
        return Err("Patient name is required.".into());
    }
    let mut cases = load_cases(env)?;
    if case.consultation_date.trim().is_empty() {
        case.consultation_date = env.today_iso();
    }
    if case.status.trim().is_empty() {
        case.status = "Active - Evaluation".into();
    }
    if !case.id.trim().is_empty() {
        if let Some(pos) = cases.iter().position(|c| c.id == case.id) {
            cases[pos] = case.clone();
            save_cases(env, &cases)?;
            return Ok(case);
        }
    }
    let existing: BTreeSet<String> = cases.iter().map(|c| c.id.clone()).collect();
    let base_ts = env.unix_millis();
    let mut id = format!("CASE-{base_ts}");
    let mut bump = 1u32;
    while existing.contains(&id) {
        id = format!("CASE-{base_ts}-{bump}");
        bump += 1;
    }
    case.id = id;
    cases.insert(0, case.clone());
    save_cases(env, &cases)?;
    Ok(case)
}

pub fn csv_safe_cell(raw: &str) -> String {
    let escaped = if raw.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{raw}")
    } else {
        raw.to_string()
    };
    format!("\"{}\"", escaped.replace('"', "\"\""))
}

pub fn export_cases_csv(cases: &[PatientCase]) -> String {
    let mut out = String::from("Case ID,Date,Patient Name,Age,Gender,Chief Complaint,Aggravations,Ameliorations,Thermal State,Miasm History,Simillimum,Potency,Status\r\n");
    for c in cases {
        let row = [
            csv_safe_cell(&c.id),
            csv_safe_cell(&c.consultation_date),
            csv_safe_cell(&c.patient_name),
            csv_safe_cell(&c.age),
            csv_safe_cell(&c.gender),
            csv_safe_cell(&c.chief_complaint),
            csv_safe_cell(&c.aggravations),
            csv_safe_cell(&c.ameliorations),
            csv_safe_cell(&c.thermal_state),
            csv_safe_cell(&c.miasm_history),
            csv_safe_cell(&c.simillimum),
            csv_safe_cell(&c.potency_schedule),
            csv_safe_cell(&c.status),
        ];
        out.push_str(&row.join(","));
        out.push_str("\r\n");
    }
    out
}

pub fn load_config(env: &dyn StudioEnv) -> std::collections::BTreeMap<String, JsonValue> {
    let mut map = std::collections::BTreeMap::new();
    map.insert("theme".into(), JsonValue::String("aero-teal".into()));
    map.insert("font_size".into(), JsonValue::String("13px".into()));
    map.insert("practitioner".into(), JsonValue::String("Dr. Sohil Momin".into()));
    map.insert("clinic_name".into(), JsonValue::String("Homeopathy Clinical Knowledge Studio".into()));
    map.insert("default_potency".into(), JsonValue::String("30C".into()));
    let path = env.data_dir().join(SETTINGS_FILE);
    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(val) = parse_json(&raw) {
            if let Some(obj) = val.as_object() {
                for (k, v) in obj {
                    map.insert(k.clone(), v.clone());
                }
            }
        }
    }
    map
}

pub fn save_config(
    env: &dyn StudioEnv,
    patch: &std::collections::BTreeMap<String, JsonValue>,
) -> Result<std::collections::BTreeMap<String, JsonValue>, String> {
    let mut current = load_config(env);
    for key in ["theme", "font_size", "practitioner", "clinic_name", "default_potency"] {
        if let Some(v) = patch.get(key) {
            current.insert(key.into(), v.clone());
        }
    }
    let path = env.data_dir().join(SETTINGS_FILE);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
    }
    fs::write(&path, JsonValue::Object(current.clone()).to_pretty_string() + "\n")
        .map_err(|e| format!("write settings failed: {e}"))?;
    Ok(current)
}

fn default_notes(today: &str) -> Vec<ClinicalNote> {
    vec![
        ClinicalNote {
            id: "note-001".into(),
            title: "Study Guide: Aconitum vs Belladonna in Acute Fever".into(),
            date: today.to_string(),
            category: "Comparative Materia Medica".into(),
            content: "Aconitum Napellus is indicated in acute, sudden onset fevers after exposure to cold dry wind with intense restlessness, fear, and tachycardia.\n\nBelladonna is marked by intense cerebral congestion, dilated pupils, throbbing carotids, and dry burning heat with sudden onset and decline.".into(),
        },
        ClinicalNote {
            id: "note-002".into(),
            title: "Repertory Rubrics: Gastric Heartburn & Modalities".into(),
            date: today.to_string(),
            category: "Clinical Case Notes".into(),
            content: "Nux Vomica: Aggravation morning, stimulants, rich spicy foods. Amelioration sleep and resting.\n\nArsenicum Album: Burning pains better from heat, midnight aggravation, extreme anxiety and thirst for small frequent sips.".into(),
        },
    ]
}
