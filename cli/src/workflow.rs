use std::collections::BTreeMap;
use std::path::Path;

use crate::cli::{Action, CasesCmd, NotesCmd};
use crate::core::{find_affliction, find_article, find_organon, find_remedy, repertorize, search_all};
use crate::data::{bibliography_text, disclaimer_text, principles_text, KnowledgeBase};
use crate::json::JsonValue;
use crate::model::PatientCase;
use crate::storage::{
    add_case, add_note, cases_path, dedupe_notes, delete_case, delete_note, load_cases,
    load_notes, notes_path, restore_cases, backup_cases,
};
use crate::system_ops::StudioEnv;

pub const APP_VERSION: &str = "3.0.0";

pub fn execute_action(action: Action, env: &dyn StudioEnv) -> Result<i32, String> {
    let kb = KnowledgeBase::load()?;
    match action {
        Action::Help => {
            print_help();
            Ok(0)
        }
        Action::Version => {
            println!("homeopathy {APP_VERSION}");
            Ok(0)
        }
        Action::Status { json } => run_status(&kb, env, json),
        Action::Doctor { json } => run_doctor(&kb, env, json),
        Action::Remedy { name, full, json } => run_remedy(&kb, name, full, json),
        Action::Affliction { name, json } => run_affliction(&kb, name, json),
        Action::Search { query, scope, limit, json } => run_search(&kb, env, &query, scope, limit, json),
        Action::Repertorize { terms, must, exclude, limit, json } => {
            run_repertorize(&kb, &terms, &must, &exclude, limit, json)
        }
        Action::Organon { target, json } => run_organon(&kb, target, json),
        Action::Articles { target, json } => run_articles(&kb, target, json),
        Action::Principles { json } => print_doc("Principles of Homeopathy", "Dr. Sohil Momin", &principles_text()?, json),
        Action::Bibliography { json } => print_doc("Homeopathic Bibliography", "Dr. Sohil Momin", &bibliography_text()?, json),
        Action::Disclaimer { json } => print_doc("Medical Disclaimer", "Dr. Sohil Momin", &disclaimer_text()?, json),
        Action::Notes { cmd, json } => run_notes(env, cmd, json),
        Action::Cases { cmd, json } => run_cases(env, cmd, json),
        Action::Gui => crate::server::run_gui_server(false).map(|()| 0),
    }
}

fn print_help() {
    println!(
        "Modern 64-bit Homeopathy Clinical Knowledge Studio & Repertory (v{APP_VERSION})

Usage: homeopathy.exe [OPTIONS] [COMMAND]

Commands:
  status        Inspect database counts, author attribution, and system telemetry
  doctor        Verify embedded datasets, local storage directory, and GUI prerequisites
  remedy        Browse or query Homeopathic Materia Medica remedies (104 total)
  affliction    Browse or query Clinical Afflictions Repertory (145 conditions)
  search        Multi-repertory keyword search across remedies, conditions, Organon, articles & notes
  repertorize   Grade-weighted differential repertorisation across multiple symptoms
  organon       Browse or read Samuel Hahnemann's Organon of Medicine (6th Ed., 22 sections)
  articles      Browse or read Clinical Advisory & Case-Taking monographs (12 articles)
  principles    View foundational Principles of Homeopathy
  bibliography  View classical Homeopathic Bibliography and medical references
  disclaimer    View medical and educational disclaimer
  notes         Manage clinical study journal & notes (list | show | add | delete | dedupe)
  cases         Manage Hahnemannian patient case dossiers (list | show | add | delete | backup | restore)
  gui           Launch the standalone local desktop GUI directly (no external Python required)
  help          Print this help message

Options:
      --json     Output structured JSON
  -h, --help     Print help
  -V, --version  Print version"
    );
}

fn run_status(kb: &KnowledgeBase, env: &dyn StudioEnv, json: bool) -> Result<i32, String> {
    let hw = env.hardware_info();
    let notes = load_notes(env)?;
    let cases = load_cases(env)?;
    if json {
        let mut hw_map = BTreeMap::new();
        hw_map.insert("cpu_brand".into(), JsonValue::String(hw.cpu_brand));
        hw_map.insert("os_version".into(), JsonValue::String(hw.os_version));
        hw_map.insert("total_ram_mb".into(), JsonValue::Number(hw.total_ram_mb as f64));
        hw_map.insert("free_ram_mb".into(), JsonValue::Number(hw.free_ram_mb as f64));

        let mut root = BTreeMap::new();
        root.insert("application".into(), JsonValue::String("Homeopathy Clinical Knowledge Studio".into()));
        root.insert("version".into(), JsonValue::String(format!("{APP_VERSION} Modernized")));
        root.insert("author".into(), JsonValue::String("Dr. Sohil Momin".into()));
        root.insert("website".into(), JsonValue::String("www.drsamonline.github.com".into()));
        root.insert("license".into(), JsonValue::String("PolyForm Noncommercial License 1.0.0".into()));
        root.insert("today".into(), JsonValue::String(env.today_iso()));
        root.insert("remedies_count".into(), JsonValue::Number(kb.remedies.len() as f64));
        root.insert("afflictions_count".into(), JsonValue::Number(kb.afflictions.len() as f64));
        root.insert("organon_sections".into(), JsonValue::Number(kb.organon.len() as f64));
        root.insert("articles_count".into(), JsonValue::Number(kb.articles.len() as f64));
        root.insert("notes_count".into(), JsonValue::Number(notes.len() as f64));
        root.insert("cases_count".into(), JsonValue::Number(cases.len() as f64));
        root.insert("data_dir".into(), JsonValue::String(env.data_dir().display().to_string()));
        root.insert("hardware".into(), JsonValue::Object(hw_map));
        println!("{}", JsonValue::Object(root).to_pretty_string());
    } else {
        println!("============================================================");
        println!(" HOMEOPATHY CLINICAL KNOWLEDGE STUDIO (v{APP_VERSION})");
        println!(" Author: Dr. Sohil Momin | www.drsamonline.github.com");
        println!(" License: PolyForm Noncommercial License 1.0.0");
        println!("============================================================");
        println!(" Remedies:         {}", kb.remedies.len());
        println!(" Afflictions:      {}", kb.afflictions.len());
        println!(" Organon Sections: {}", kb.organon.len());
        println!(" Clinical Articles:{}", kb.articles.len());
        println!(" Study Notes:      {}", notes.len());
        println!(" Patient Cases:    {}", cases.len());
        println!(" Local Date:       {}", env.today_iso());
        println!(" Data Dir:         {}", env.data_dir().display());
        println!(" OS / CPU:         {} | {}", hw.os_version, hw.cpu_brand);
        println!(" Memory:           {} MB free / {} MB total", hw.free_ram_mb, hw.total_ram_mb);
    }
    Ok(0)
}

fn run_doctor(kb: &KnowledgeBase, env: &dyn StudioEnv, json: bool) -> Result<i32, String> {
    let data_dir = env.data_dir();
    let python_ok = env.check_command("python", &["--version"]);
    let has_placeholders = kb.remedies.iter().any(|r| {
        r.fields().iter().any(|(_, v)| v.contains("***"))
    }) || kb.afflictions.iter().any(|a| {
        a.remedies.iter().any(|r| r.symptom.contains("***"))
    });
    let notes_ok = load_notes(env).is_ok();
    let cases_ok = load_cases(env).is_ok();
    let healthy = !kb.remedies.is_empty()
        && !kb.afflictions.is_empty()
        && !kb.organon.is_empty()
        && !kb.articles.is_empty()
        && !has_placeholders
        && notes_ok
        && cases_ok;

    if json {
        let mut m = BTreeMap::new();
        m.insert("version".into(), JsonValue::String(APP_VERSION.into()));
        m.insert("healthy".into(), JsonValue::Bool(healthy));
        m.insert("remedies_loaded".into(), JsonValue::Number(kb.remedies.len() as f64));
        m.insert("afflictions_loaded".into(), JsonValue::Number(kb.afflictions.len() as f64));
        m.insert("organon_loaded".into(), JsonValue::Number(kb.organon.len() as f64));
        m.insert("articles_loaded".into(), JsonValue::Number(kb.articles.len() as f64));
        m.insert("zero_placeholders".into(), JsonValue::Bool(!has_placeholders));
        m.insert("notes_store_ok".into(), JsonValue::Bool(notes_ok));
        m.insert("cases_store_ok".into(), JsonValue::Bool(cases_ok));
        m.insert("python_available".into(), JsonValue::Bool(python_ok));
        m.insert("data_dir".into(), JsonValue::String(data_dir.display().to_string()));
        m.insert("notes_file".into(), JsonValue::String(notes_path(env).display().to_string()));
        m.insert("cases_file".into(), JsonValue::String(cases_path(env).display().to_string()));
        println!("{}", JsonValue::Object(m).to_pretty_string());
    } else {
        println!("Homeopathy Studio Doctor (v{APP_VERSION}): {}", if healthy { "HEALTHY" } else { "ATTENTION" });
        println!("  Datasets:     {} remedies, {} afflictions, {} Organon, {} articles", kb.remedies.len(), kb.afflictions.len(), kb.organon.len(), kb.articles.len());
        println!("  Data Hygiene: {}", if !has_placeholders { "PASS (0 placeholder artifacts)" } else { "WARN" });
        println!("  Local Stores: notes={}, cases={} ({})", notes_ok, cases_ok, data_dir.display());
        println!("  Python Host:  {}", if python_ok { "OK" } else { "Missing (using embedded .venv if present)" });
    }
    Ok(if healthy { 0 } else { 1 })
}

fn run_remedy(kb: &KnowledgeBase, name: Option<String>, full: bool, json: bool) -> Result<i32, String> {
    match name {
        None => {
            if json {
                let arr = kb
                    .remedies
                    .iter()
                    .map(|r| if full { r.to_json() } else { r.to_summary_json() })
                    .collect();
                println!("{}", JsonValue::Array(arr).to_pretty_string());
            } else {
                println!("============================================================");
                println!(" MATERIA MEDICA REMEDIES CATALOG ({} Total)", kb.remedies.len());
                println!("============================================================");
                println!("{:<4} {:<30} {:<30} Potency", "#", "Homeopathic Remedy", "Common English Name");
                println!("------------------------------------------------------------");
                for (idx, r) in kb.remedies.iter().enumerate() {
                    println!("{:<4} {:<30} {:<30} {}", idx + 1, r.homeo_name, r.english, r.potency);
                }
            }
            Ok(0)
        }
        Some(q) => {
            let Some(r) = find_remedy(kb, &q) else {
                if json {
                    println!("{{\"error\": \"No remedy found matching '{}'.\"}}", crate::json::json_escape(&q));
                } else {
                    eprintln!("Error: No remedy found matching '{q}'. Run 'homeopathy remedy' to list all.");
                }
                return Ok(1);
            };
            if json {
                println!("{}", r.to_json().to_pretty_string());
            } else {
                println!("============================================================");
                println!(" REMEDY: {} ({})", r.homeo_name.to_ascii_uppercase(), r.english);
                println!(" Recommended Potency: {}", if r.potency.is_empty() { "6x to 30C" } else { &r.potency });
                if !r.affliction.is_empty() {
                    println!(" Associated Afflictions: {}", r.affliction);
                }
                println!("------------------------------------------------------------");
                for (label, val) in r.fields() {
                    if !val.is_empty() && label != "Associated Afflictions" {
                        println!(" [{:<15}]: {}", label, val.replace('\n', "\n                   "));
                    }
                }
                println!("============================================================");
            }
            Ok(0)
        }
    }
}

fn run_affliction(kb: &KnowledgeBase, name: Option<String>, json: bool) -> Result<i32, String> {
    match name {
        None => {
            if json {
                let arr = kb.afflictions.iter().map(|a| a.to_json()).collect();
                println!("{}", JsonValue::Array(arr).to_pretty_string());
            } else {
                println!("============================================================");
                println!(" CLINICAL AFFLICTIONS REPERTORY ({} Conditions)", kb.afflictions.len());
                println!("============================================================");
                println!("{:<4} {:<38} Remedies", "#", "Affliction / Condition");
                println!("------------------------------------------------------------");
                for (idx, a) in kb.afflictions.iter().enumerate() {
                    println!("{:<4} {:<38} {}", idx + 1, a.affliction, a.remedies.len());
                }
                println!("Run 'homeopathy affliction <name>' to view comparative remedy differential.");
            }
            Ok(0)
        }
        Some(q) => {
            let Some(a) = find_affliction(kb, &q) else {
                if json {
                    println!("{{\"error\": \"No affliction found matching '{}'.\"}}", crate::json::json_escape(&q));
                } else {
                    eprintln!("Error: No affliction found matching '{q}'. Run 'homeopathy affliction' to list all.");
                }
                return Ok(1);
            };
            if json {
                println!("{}", a.to_json().to_pretty_string());
            } else {
                println!("============================================================");
                println!(" CLINICAL REPERTORY: {}", a.affliction);
                if !a.dosage.is_empty() {
                    println!(" Recommended Dosage: {}", a.dosage);
                }
                if !a.clinical_note.is_empty() {
                    println!(" Clinical Note: {}", a.clinical_note);
                }
                println!(" Indicated Remedies: {}", a.remedies.len());
                println!("------------------------------------------------------------");
                for rem in &a.remedies {
                    println!(" [+] REMEDY #{}: {} ({})", rem.slot, rem.homeo_name, rem.common_name);
                    if !rem.symptom.is_empty() {
                        println!("     Differentiating Indication: {}", rem.symptom.replace('\n', "\n     "));
                    }
                }
                println!("============================================================");
            }
            Ok(0)
        }
    }
}

fn run_search(
    kb: &KnowledgeBase,
    env: &dyn StudioEnv,
    query: &str,
    scope: crate::core::SearchScope,
    limit: usize,
    json: bool,
) -> Result<i32, String> {
    let notes = load_notes(env)?;
    let (total_found, hits) = search_all(kb, &notes, query, scope, limit);
    if json {
        let mut m = BTreeMap::new();
        m.insert("query".into(), JsonValue::String(query.into()));
        m.insert("limit".into(), JsonValue::Number(limit as f64));
        m.insert("total_found".into(), JsonValue::Number(total_found as f64));
        m.insert("results".into(), JsonValue::Array(hits.iter().map(|h| h.to_json()).collect()));
        println!("{}", JsonValue::Object(m).to_pretty_string());
    } else if hits.is_empty() {
        println!("No matching entries found for '{query}'.");
    } else {
        println!("============================================================");
        println!(" KNOWLEDGE BASE SEARCH: '{query}' (Showing {} of {total_found} Results)", hits.len());
        println!("============================================================");
        for h in &hits {
            println!(" [{}] {} ({})", h.source_type, h.primary_name, h.secondary_name);
            println!("     Field: {}", h.matched_field);
            println!("     Match: {}", h.snippet);
        }
    }
    Ok(0)
}

fn run_repertorize(
    kb: &KnowledgeBase,
    terms: &[String],
    must: &[String],
    exclude: &[String],
    limit: usize,
    json: bool,
) -> Result<i32, String> {
    let candidates = repertorize(kb, terms, must, exclude, limit);
    if json {
        let mut m = BTreeMap::new();
        m.insert("terms".into(), JsonValue::Array(terms.iter().cloned().map(JsonValue::String).collect()));
        m.insert("total_candidates".into(), JsonValue::Number(candidates.len() as f64));
        m.insert("candidates".into(), JsonValue::Array(candidates.iter().map(|c| c.to_json()).collect()));
        println!("{}", JsonValue::Object(m).to_pretty_string());
    } else if candidates.is_empty() {
        println!("No differential remedies matched the supplied symptoms.");
    } else {
        println!("============================================================");
        println!(" DIFFERENTIAL REPERTORISATION ({} Ranked Remedies)", candidates.len());
        println!("============================================================");
        for (idx, c) in candidates.iter().enumerate() {
            println!(
                " #{:<2} {} ({}) | Score: {} | Matched: {} term(s) | Potency: {}",
                idx + 1,
                c.homeo_name,
                c.common_name,
                c.score,
                c.matched_terms.len(),
                c.potency
            );
            for ev in &c.matched_evidence {
                println!("     - {ev}");
            }
        }
    }
    Ok(0)
}

fn run_organon(kb: &KnowledgeBase, target: Option<String>, json: bool) -> Result<i32, String> {
    match target {
        None => {
            if json {
                let arr = kb.organon.iter().map(|o| o.to_json(false)).collect();
                println!("{}", JsonValue::Array(arr).to_pretty_string());
            } else {
                println!("============================================================");
                println!(" ORGANON OF MEDICINE (6TH EDITION) — {} SECTIONS", kb.organon.len());
                println!("============================================================");
                for o in &kb.organon {
                    println!(" {:<7} {:<12} {}", o.section_id, o.range, o.title);
                }
            }
            Ok(0)
        }
        Some(q) => {
            let Some(sec) = find_organon(kb, &q) else {
                if json {
                    println!("{{\"error\": \"No Organon section matching '{}'.\"}}", crate::json::json_escape(&q));
                } else {
                    eprintln!("Error: No Organon section matching '{q}'.");
                }
                return Ok(1);
            };
            if json {
                println!("{}", sec.to_json(true).to_pretty_string());
            } else {
                println!("============================================================");
                println!(" {} ({}) — {}", sec.section_id, sec.range, sec.title);
                println!("============================================================");
                println!("{}", sec.content);
            }
            Ok(0)
        }
    }
}

fn run_articles(kb: &KnowledgeBase, target: Option<String>, json: bool) -> Result<i32, String> {
    match target {
        None => {
            if json {
                let arr = kb.articles.iter().map(|a| a.to_json(false)).collect();
                println!("{}", JsonValue::Array(arr).to_pretty_string());
            } else {
                println!("============================================================");
                println!(" CLINICAL ADVISORY MONOGRAPHS ({} Articles)", kb.articles.len());
                println!("============================================================");
                for a in &kb.articles {
                    println!(" {:<8} [{}] {}", a.id, a.category, a.title);
                }
            }
            Ok(0)
        }
        Some(q) => {
            let Some(art) = find_article(kb, &q) else {
                if json {
                    println!("{{\"error\": \"No article matching '{}'.\"}}", crate::json::json_escape(&q));
                } else {
                    eprintln!("Error: No article matching '{q}'.");
                }
                return Ok(1);
            };
            if json {
                println!("{}", art.to_json(true).to_pretty_string());
            } else {
                println!("============================================================");
                println!(" {} — {} ({})", art.id, art.title, art.category);
                println!(" Author: {}", art.author);
                println!("============================================================");
                println!("{}", art.content);
            }
            Ok(0)
        }
    }
}

fn print_doc(title: &str, author: &str, content: &str, json: bool) -> Result<i32, String> {
    if json {
        let mut m = BTreeMap::new();
        m.insert("title".into(), JsonValue::String(title.into()));
        m.insert("author".into(), JsonValue::String(author.into()));
        m.insert("content".into(), JsonValue::String(content.replace("\r\n", "\n")));
        println!("{}", JsonValue::Object(m).to_pretty_string());
    } else {
        println!("{}", content.replace("\r\n", "\n"));
    }
    Ok(0)
}

fn run_notes(env: &dyn StudioEnv, cmd: NotesCmd, json: bool) -> Result<i32, String> {
    match cmd {
        NotesCmd::List => {
            let notes = load_notes(env)?;
            if json {
                let arr = notes.iter().map(|n| n.to_json()).collect();
                println!("{}", JsonValue::Array(arr).to_pretty_string());
            } else {
                println!("============================================================");
                println!(" CLINICAL STUDY JOURNAL & CASE NOTES ({} Notes)", notes.len());
                println!("============================================================");
                for n in &notes {
                    println!("\n[*] [{}] {} (ID: {}, Date: {})", n.category, n.title, n.id, n.date);
                    println!("------------------------------------------------------------");
                    println!("{}", n.content);
                }
            }
            Ok(0)
        }
        NotesCmd::Show { id } => {
            let notes = load_notes(env)?;
            let Some(note) = notes.iter().find(|n| n.id == id) else {
                eprintln!("Error: Note '{id}' not found.");
                return Ok(1);
            };
            if json {
                println!("{}", note.to_json().to_pretty_string());
            } else {
                println!("[{}] {} ({}, {})", note.category, note.title, note.id, note.date);
                println!("{}", note.content);
            }
            Ok(0)
        }
        NotesCmd::Add { title, category, content } => {
            let note = add_note(env, &title, &category, &content)?;
            if json {
                println!("{}", note.to_json().to_pretty_string());
            } else {
                println!("CLINICAL STUDY NOTE ADDED SUCCESSFULLY");
                println!(" ID:       {}", note.id);
                println!(" Date:     {}", note.date);
                println!(" Title:    {}", note.title);
                println!(" Category: {}", note.category);
                println!(" Content:  {}", note.content);
            }
            Ok(0)
        }
        NotesCmd::Delete { id } => {
            let removed = delete_note(env, &id)?;
            if json {
                println!("{{\"deleted\": {}, \"id\": \"{}\"}}", removed, crate::json::json_escape(&id));
            } else if removed {
                println!("Deleted note '{id}'.");
            } else {
                eprintln!("Error: Note '{id}' not found.");
            }
            Ok(if removed { 0 } else { 1 })
        }
        NotesCmd::Dedupe => {
            let (removed, remaining) = dedupe_notes(env)?;
            if json {
                println!("{{\"removed\": {removed}, \"remaining\": {remaining}}}");
            } else {
                println!("Removed {removed} duplicate note(s); {remaining} unique note(s) remain.");
            }
            Ok(0)
        }
    }
}

fn run_cases(env: &dyn StudioEnv, cmd: CasesCmd, json: bool) -> Result<i32, String> {
    match cmd {
        CasesCmd::List => {
            let cases = load_cases(env)?;
            if json {
                let arr = cases.iter().map(|c| c.to_json()).collect();
                println!("{}", JsonValue::Array(arr).to_pretty_string());
            } else {
                println!("============================================================");
                println!(" PATIENT CLINICAL CASE DOSSIERS ({} Cases)", cases.len());
                println!("============================================================");
                for c in &cases {
                    println!(
                        " {} | {} ({}/{}) | {} | Rx: {} {} | [{}]",
                        c.id, c.patient_name, c.age, c.gender, c.chief_complaint, c.simillimum, c.potency_schedule, c.status
                    );
                }
            }
            Ok(0)
        }
        CasesCmd::Show { id } => {
            let cases = load_cases(env)?;
            let Some(c) = cases.iter().find(|c| c.id == id) else {
                eprintln!("Error: Case '{id}' not found.");
                return Ok(1);
            };
            if json {
                println!("{}", c.to_json().to_pretty_string());
            } else {
                println!("============================================================");
                println!(" PATIENT CLINICAL CASE DOSSIER: {} ({})", c.patient_name, c.id);
                println!(" Date: {} | Age/Sex: {} {} | Status: {}", c.consultation_date, c.age, c.gender, c.status);
                println!(" Chief Complaint: {}", c.chief_complaint);
                println!(" Simillimum: {} ({})", c.simillimum, c.potency_schedule);
                println!("============================================================");
            }
            Ok(0)
        }
        CasesCmd::Add {
            patient_name,
            age,
            gender,
            chief_complaint,
            simillimum,
            potency_schedule,
            status,
        } => {
            let new_case = PatientCase {
                id: String::new(),
                patient_name,
                age,
                gender,
                contact: String::new(),
                occupation: String::new(),
                consultation_date: env.today_iso(),
                chief_complaint,
                location_sensation: String::new(),
                aggravations: String::new(),
                ameliorations: String::new(),
                concomitants: String::new(),
                exciting_cause: String::new(),
                thermal_state: String::new(),
                thirst_appetite: String::new(),
                cravings_aversions: String::new(),
                sleep_dreams: String::new(),
                perspiration_discharges: String::new(),
                bowel_bladder: String::new(),
                temperament: String::new(),
                fears_anxieties: String::new(),
                consolation_reaction: String::new(),
                emotional_stress: String::new(),
                memory_concentration: String::new(),
                mood_fluctuations: String::new(),
                miasm_history: String::new(),
                simillimum,
                potency_schedule,
                follow_up_notes: String::new(),
                status,
                dietary_guidance: String::new(),
            };
            let saved = add_case(env, new_case)?;
            if json {
                println!("{}", saved.to_json().to_pretty_string());
            } else {
                println!("Saved Patient Case {} ({}) on {}", saved.id, saved.patient_name, saved.consultation_date);
            }
            Ok(0)
        }
        CasesCmd::Delete { id } => {
            let removed = delete_case(env, &id)?;
            if json {
                println!("{{\"deleted\": {}, \"id\": \"{}\"}}", removed, crate::json::json_escape(&id));
            } else if removed {
                println!("Deleted patient case '{id}'.");
            } else {
                eprintln!("Error: Case '{id}' not found.");
            }
            Ok(if removed { 0 } else { 1 })
        }
        CasesCmd::Backup { dest } => {
            let (count, path) = backup_cases(env, Path::new(&dest))?;
            if json {
                println!("{{\"exported\": {count}, \"path\": \"{}\"}}", crate::json::json_escape(&path.display().to_string()));
            } else {
                println!("Exported {count} patient case(s) to {}", path.display());
            }
            Ok(0)
        }
        CasesCmd::Restore { src } => {
            let count = restore_cases(env, Path::new(&src))?;
            if json {
                println!("{{\"restored\": {count}, \"source\": \"{}\"}}", crate::json::json_escape(&src));
            } else {
                println!("Restored {count} patient case(s) from {src}");
            }
            Ok(0)
        }
    }
}
