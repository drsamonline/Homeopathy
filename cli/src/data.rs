use crate::json::{parse_json, JsonValue};
use crate::lz::decompress;
use crate::model::{Affliction, AfflictionRemedy, ClinicalArticle, OrganonSection, Remedy};

const REMEDIES_LZ: &[u8] = include_bytes!("../assets/remedies.json.lz");
const AFFLICTIONS_LZ: &[u8] = include_bytes!("../assets/afflictions.json.lz");
const ORGANON_LZ: &[u8] = include_bytes!("../assets/organon.json.lz");
const ARTICLES_LZ: &[u8] = include_bytes!("../assets/articles.json.lz");
const PRINCIPLES_LZ: &[u8] = include_bytes!("../assets/principles.txt.lz");
const BIBLIOGRAPHY_LZ: &[u8] = include_bytes!("../assets/bibliography.txt.lz");
const DISCLAIMER_LZ: &[u8] = include_bytes!("../assets/disclaimer.txt.lz");

#[derive(Debug, Clone)]
pub struct KnowledgeBase {
    pub remedies: Vec<Remedy>,
    pub afflictions: Vec<Affliction>,
    pub organon: Vec<OrganonSection>,
    pub articles: Vec<ClinicalArticle>,
}

fn decode_utf8(bytes: &[u8]) -> Result<String, String> {
    let raw = decompress(bytes)?;
    String::from_utf8(raw).map_err(|e| format!("UTF-8 decode error: {e}"))
}

pub fn principles_text() -> Result<String, String> {
    decode_utf8(PRINCIPLES_LZ)
}

pub fn bibliography_text() -> Result<String, String> {
    decode_utf8(BIBLIOGRAPHY_LZ)
}

pub fn disclaimer_text() -> Result<String, String> {
    decode_utf8(DISCLAIMER_LZ)
}

impl KnowledgeBase {
    pub fn load() -> Result<Self, String> {
        let remedies = parse_remedies(&decode_utf8(REMEDIES_LZ)?)?;
        let afflictions = parse_afflictions(&decode_utf8(AFFLICTIONS_LZ)?)?;
        let organon = parse_organon(&decode_utf8(ORGANON_LZ)?)?;
        let articles = parse_articles(&decode_utf8(ARTICLES_LZ)?)?;
        Ok(Self {
            remedies,
            afflictions,
            organon,
            articles,
        })
    }
}

fn parse_remedies(raw: &str) -> Result<Vec<Remedy>, String> {
    let val = parse_json(raw).map_err(|e| format!("remedies.json: {e}"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| "remedies.json: expected JSON array".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if item.as_object().is_none() {
            continue;
        }
        out.push(Remedy {
            homeo_name: clean_field(item, "HomeoName"),
            english: clean_field(item, "English"),
            potency: clean_field(item, "Potency"),
            affliction: clean_field(item, "Affliction"),
            mind: clean_field(item, "Mind"),
            pain: clean_field(item, "Pain"),
            fever: clean_field(item, "Fever"),
            face: clean_field(item, "Face"),
            eyes: clean_field(item, "Eyes"),
            ears: clean_field(item, "Ears"),
            nose: clean_field(item, "Nose"),
            mouth: clean_field(item, "Mouth"),
            throat: clean_field(item, "Throat"),
            respiratory: clean_field(item, "Respiratory"),
            circulatory: clean_field(item, "Circulatory"),
            abdomen: clean_field(item, "Abdomen"),
            stool: clean_field(item, "Stool"),
            urine: clean_field(item, "Urine"),
            female: clean_field(item, "Female"),
            male: clean_field(item, "Male"),
            back: clean_field(item, "Back"),
            extremities: clean_field(item, "Extremities"),
            skin: clean_field(item, "Skin"),
            modalities: clean_field(item, "Modalities"),
            additional: clean_field(item, "Additional"),
        });
    }
    Ok(out)
}

fn parse_afflictions(raw: &str) -> Result<Vec<Affliction>, String> {
    let val = parse_json(raw).map_err(|e| format!("afflictions.json: {e}"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| "afflictions.json: expected JSON array".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if item.as_object().is_none() {
            continue;
        }
        let mut remedies = Vec::new();
        for slot in 1..=7 {
            let hn = clean_field(item, &format!("HomeoName{slot}"));
            let cn = clean_field(item, &format!("CommonName{slot}"));
            let sym = clean_field(item, &format!("Sympt{slot}"));
            if !hn.is_empty() {
                remedies.push(AfflictionRemedy {
                    slot,
                    homeo_name: hn,
                    common_name: cn,
                    symptom: sym,
                });
            }
        }
        out.push(Affliction {
            affliction: clean_field(item, "Affliction"),
            dosage: clean_field(item, "Dosage"),
            clinical_note: clean_field(item, "ClinicalNote"),
            remedies,
        });
    }
    Ok(out)
}

fn parse_organon(raw: &str) -> Result<Vec<OrganonSection>, String> {
    let val = parse_json(raw).map_err(|e| format!("organon.json: {e}"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| "organon.json: expected JSON array".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if item.as_object().is_none() {
            continue;
        }
        out.push(OrganonSection {
            section_id: clean_field(item, "section_id"),
            range: clean_field(item, "range"),
            title: clean_field(item, "title"),
            subtitle: clean_field(item, "subtitle"),
            content: clean_field(item, "content"),
        });
    }
    Ok(out)
}

fn parse_articles(raw: &str) -> Result<Vec<ClinicalArticle>, String> {
    let val = parse_json(raw).map_err(|e| format!("articles.json: {e}"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| "articles.json: expected JSON array".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if item.as_object().is_none() {
            continue;
        }
        out.push(ClinicalArticle {
            id: clean_field(item, "id"),
            title: clean_field(item, "title"),
            category: clean_field(item, "category"),
            author: clean_field(item, "author"),
            summary: clean_field(item, "summary"),
            content: clean_field(item, "content"),
        });
    }
    Ok(out)
}

fn clean_field(item: &JsonValue, key: &str) -> String {
    item.get_str(key).trim().replace("\r\n", "\n")
}
