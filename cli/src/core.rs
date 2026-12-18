use std::collections::{BTreeMap, BTreeSet};

use crate::data::KnowledgeBase;
use crate::model::{
    Affliction, ClinicalArticle, ClinicalNote, OrganonSection, Remedy, RepertoryCandidate, SearchHit,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchScope {
    All,
    Remedy,
    Affliction,
    Organon,
    Article,
    Note,
}

impl SearchScope {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "all" | "" => Some(Self::All),
            "remedy" | "remedies" | "materia" => Some(Self::Remedy),
            "affliction" | "afflictions" | "repertory" => Some(Self::Affliction),
            "organon" => Some(Self::Organon),
            "article" | "articles" => Some(Self::Article),
            "note" | "notes" => Some(Self::Note),
            _ => None,
        }
    }
}

pub fn find_remedy<'a>(kb: &'a KnowledgeBase, query: &str) -> Option<&'a Remedy> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    // Exact Latin or English name first
    if let Some(r) = kb
        .remedies
        .iter()
        .find(|r| r.homeo_name.to_ascii_lowercase() == q || r.english.to_ascii_lowercase() == q)
    {
        return Some(r);
    }
    // Prefix match next
    if let Some(r) = kb.remedies.iter().find(|r| {
        r.homeo_name.to_ascii_lowercase().starts_with(&q)
            || r.english.to_ascii_lowercase().starts_with(&q)
    }) {
        return Some(r);
    }
    // Substring match
    if let Some(r) = kb.remedies.iter().find(|r| {
        r.homeo_name.to_ascii_lowercase().contains(&q)
            || r.english.to_ascii_lowercase().contains(&q)
    }) {
        return Some(r);
    }
    // Multi-word normalized botanical abbreviation match (e.g. "Hepar Sulphuris Calc." -> "Hepar sulphuris calcareum")
    let q_words: Vec<&str> = q
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if q_words.len() >= 2 {
        return kb.remedies.iter().find(|r| {
            let h_low = r.homeo_name.to_ascii_lowercase();
            let h_words: Vec<&str> = h_low
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|w| !w.is_empty())
                .collect();
            h_words.len() >= 2
                && h_words[0] == q_words[0]
                && (h_words[1].starts_with(q_words[1])
                    || q_words[1].starts_with(h_words[1])
                    || (h_words[1].len() >= 5
                        && q_words[1].len() >= 5
                        && h_words[1][..5] == q_words[1][..5]))
        });
    }
    None
}

pub fn find_affliction<'a>(kb: &'a KnowledgeBase, query: &str) -> Option<&'a Affliction> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    if let Some(a) = kb
        .afflictions
        .iter()
        .find(|a| a.affliction.to_ascii_lowercase() == q)
    {
        return Some(a);
    }
    if let Some(a) = kb
        .afflictions
        .iter()
        .find(|a| a.affliction.to_ascii_lowercase().starts_with(&q))
    {
        return Some(a);
    }
    kb.afflictions
        .iter()
        .find(|a| a.affliction.to_ascii_lowercase().contains(&q))
}

pub fn find_organon<'a>(kb: &'a KnowledgeBase, query: &str) -> Option<&'a OrganonSection> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    let normalized_num = q.trim_start_matches("sec-").trim_start_matches('0');
    if let Some(sec) = kb.organon.iter().find(|o| {
        o.section_id.to_ascii_lowercase() == q
            || o.section_id
                .to_ascii_lowercase()
                .trim_start_matches("sec-")
                .trim_start_matches('0')
                == normalized_num
    }) {
        return Some(sec);
    }
    kb.organon.iter().find(|o| {
        o.title.to_ascii_lowercase().contains(&q)
            || o.range.to_ascii_lowercase().contains(&q)
            || o.content.to_ascii_lowercase().contains(&q)
    })
}

pub fn find_article<'a>(kb: &'a KnowledgeBase, query: &str) -> Option<&'a ClinicalArticle> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    let normalized_num = q.trim_start_matches("art-").trim_start_matches('0');
    if let Some(art) = kb.articles.iter().find(|a| {
        a.id.to_ascii_lowercase() == q
            || a.id
                .to_ascii_lowercase()
                .trim_start_matches("art-")
                .trim_start_matches('0')
                == normalized_num
    }) {
        return Some(art);
    }
    kb.articles.iter().find(|a| {
        a.title.to_ascii_lowercase().contains(&q)
            || a.category.to_ascii_lowercase().contains(&q)
            || a.summary.to_ascii_lowercase().contains(&q)
    })
}

/// Unicode char-boundary-safe context snippet extractor.
pub fn make_snippet(text: &str, query: &str) -> String {
    let flat = text.replace('\n', " ");
    let clean = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() <= 140 {
        return clean;
    }
    let q_lower = query.to_ascii_lowercase();
    let lower = clean.to_ascii_lowercase();
    let match_char_idx = if let Some(byte_pos) = lower.find(&q_lower) {
        // Count characters up to the byte position safely
        lower
            .char_indices()
            .take_while(|(idx, _)| *idx < byte_pos)
            .count()
    } else {
        0
    };

    let chars: Vec<char> = clean.chars().collect();
    let start = match_char_idx.saturating_sub(45);
    let end = (start + 135).min(chars.len());
    let mut snippet: String = chars[start..end].iter().collect();
    if start > 0 {
        snippet = format!("...{snippet}");
    }
    if end < chars.len() {
        snippet.push_str("...");
    }
    snippet
}

pub fn search_all(
    kb: &KnowledgeBase,
    notes: &[ClinicalNote],
    query: &str,
    scope: SearchScope,
    limit: usize,
) -> (usize, Vec<SearchHit>) {
    let q = query.trim();
    if q.is_empty() {
        return (0, Vec::new());
    }
    let q_lower = q.to_ascii_lowercase();
    let mut hits = Vec::new();

    if matches!(scope, SearchScope::All | SearchScope::Remedy) {
        for r in &kb.remedies {
            let mut matched = false;
            for (label, val) in r.fields() {
                if !val.is_empty() && val.to_ascii_lowercase().contains(&q_lower) {
                    hits.push(SearchHit {
                        source_type: "Materia Medica".into(),
                        primary_name: r.homeo_name.clone(),
                        secondary_name: r.english.clone(),
                        matched_field: label.into(),
                        snippet: make_snippet(val, q),
                    });
                    matched = true;
                    break;
                }
            }
            if !matched
                && (r.homeo_name.to_ascii_lowercase().contains(&q_lower)
                    || r.english.to_ascii_lowercase().contains(&q_lower))
            {
                hits.push(SearchHit {
                    source_type: "Materia Medica".into(),
                    primary_name: r.homeo_name.clone(),
                    secondary_name: r.english.clone(),
                    matched_field: "Remedy Name".into(),
                    snippet: make_snippet(&r.affliction, q),
                });
            }
        }
    }

    if matches!(scope, SearchScope::All | SearchScope::Affliction) {
        for a in &kb.afflictions {
            if a.affliction.to_ascii_lowercase().contains(&q_lower) {
                hits.push(SearchHit {
                    source_type: "Bedside Repertory".into(),
                    primary_name: a.affliction.clone(),
                    secondary_name: a.dosage.clone(),
                    matched_field: "Affliction Title".into(),
                    snippet: a
                        .remedies
                        .iter()
                        .take(4)
                        .map(|r| r.homeo_name.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                });
                continue;
            }
            for rem in &a.remedies {
                if rem.homeo_name.to_ascii_lowercase().contains(&q_lower)
                    || rem.common_name.to_ascii_lowercase().contains(&q_lower)
                    || rem.symptom.to_ascii_lowercase().contains(&q_lower)
                {
                    hits.push(SearchHit {
                        source_type: "Bedside Repertory".into(),
                        primary_name: a.affliction.clone(),
                        secondary_name: format!("{} ({})", rem.homeo_name, rem.common_name),
                        matched_field: format!("Slot {} Indication", rem.slot),
                        snippet: make_snippet(&rem.symptom, q),
                    });
                    break;
                }
            }
        }
    }

    if matches!(scope, SearchScope::All | SearchScope::Organon) {
        for o in &kb.organon {
            if o.title.to_ascii_lowercase().contains(&q_lower)
                || o.content.to_ascii_lowercase().contains(&q_lower)
                || o.range.to_ascii_lowercase().contains(&q_lower)
            {
                hits.push(SearchHit {
                    source_type: "Organon".into(),
                    primary_name: format!("{} ({})", o.section_id, o.range),
                    secondary_name: o.title.clone(),
                    matched_field: "Aphorisms".into(),
                    snippet: make_snippet(&o.content, q),
                });
            }
        }
    }

    if matches!(scope, SearchScope::All | SearchScope::Article) {
        for art in &kb.articles {
            if art.title.to_ascii_lowercase().contains(&q_lower)
                || art.summary.to_ascii_lowercase().contains(&q_lower)
                || art.content.to_ascii_lowercase().contains(&q_lower)
            {
                hits.push(SearchHit {
                    source_type: "Clinical Advisory".into(),
                    primary_name: art.id.clone(),
                    secondary_name: art.title.clone(),
                    matched_field: art.category.clone(),
                    snippet: make_snippet(&art.content, q),
                });
            }
        }
    }

    if matches!(scope, SearchScope::All | SearchScope::Note) {
        for n in notes {
            if n.title.to_ascii_lowercase().contains(&q_lower)
                || n.category.to_ascii_lowercase().contains(&q_lower)
                || n.content.to_ascii_lowercase().contains(&q_lower)
            {
                hits.push(SearchHit {
                    source_type: "Clinical Note".into(),
                    primary_name: n.title.clone(),
                    secondary_name: n.date.clone(),
                    matched_field: n.category.clone(),
                    snippet: make_snippet(&n.content, q),
                });
            }
        }
    }

    let total = hits.len();
    hits.truncate(limit);
    (total, hits)
}

#[derive(Default)]
struct ScoreAccum {
    common_name: String,
    potency: String,
    score: u32,
    terms: BTreeSet<String>,
    evidence: Vec<String>,
}

/// Multi-symptom / rubric differential repertorisation across Materia Medica and Bedside Repertory.
pub fn repertorize(
    kb: &KnowledgeBase,
    raw_terms: &[String],
    must_remedies: &[String],
    exclude_remedies: &[String],
    limit: usize,
) -> Vec<RepertoryCandidate> {
    let terms: Vec<String> = raw_terms
        .iter()
        .flat_map(|s| s.split(','))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if terms.is_empty() {
        return Vec::new();
    }

    let must_lower: Vec<String> = must_remedies
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    let excl_lower: Vec<String> = exclude_remedies
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    // Canonical lookup for Remedy metadata by lowercase name
    let mut rem_meta: BTreeMap<String, (&str, &str, &str)> = BTreeMap::new();
    for r in &kb.remedies {
        rem_meta.insert(
            r.homeo_name.to_ascii_lowercase(),
            (&r.homeo_name, &r.english, &r.potency),
        );
    }

    let mut acc: BTreeMap<String, ScoreAccum> = BTreeMap::new();

    for term in &terms {
        let t_low = term.to_ascii_lowercase();

        // 1. Score Materia Medica remedies
        for r in &kb.remedies {
            let mut rem_score = 0u32;
            let mut matched_labels = Vec::new();
            for (label, val) in r.fields() {
                if val.is_empty() {
                    continue;
                }
                if val.to_ascii_lowercase().contains(&t_low) {
                    let w = if matches!(
                        label,
                        "Mind / Psych" | "Modalities" | "Additional Notes" | "Associated Afflictions"
                    ) {
                        3
                    } else {
                        2
                    };
                    rem_score += w;
                    matched_labels.push(label);
                }
            }
            if rem_score > 0 {
                let key = r.homeo_name.to_ascii_lowercase();
                let entry = acc.entry(key).or_insert_with(|| ScoreAccum {
                    common_name: r.english.clone(),
                    potency: r.potency.clone(),
                    ..Default::default()
                });
                entry.score += rem_score.min(6);
                entry.terms.insert(term.clone());
                if entry.evidence.len() < 6 {
                    entry.evidence.push(format!(
                        "'{}' in Materia Medica ({})",
                        term,
                        matched_labels.join(", ")
                    ));
                }
            }
        }

        // 2. Score Bedside Repertory slots (Slot 1 = rank 4, Slot 2..3 = rank 3, Slot 4..7 = rank 2)
        for a in &kb.afflictions {
            let aff_match = a.affliction.to_ascii_lowercase().contains(&t_low);
            for slot_rem in &a.remedies {
                let sym_match = slot_rem.symptom.to_ascii_lowercase().contains(&t_low);
                if aff_match || sym_match {
                    let rank_weight: u32 = match slot_rem.slot {
                        1 => 4,
                        2 | 3 => 3,
                        _ => 2,
                    };
                    let key = slot_rem.homeo_name.to_ascii_lowercase();
                    let fallback_meta = rem_meta.get(&key);
                    let entry = acc.entry(key.clone()).or_insert_with(|| ScoreAccum {
                        common_name: if !slot_rem.common_name.is_empty() {
                            slot_rem.common_name.clone()
                        } else {
                            fallback_meta.map(|m| m.1.to_string()).unwrap_or_default()
                        },
                        potency: fallback_meta
                            .map(|m| m.2.to_string())
                            .unwrap_or_else(|| a.dosage.clone()),
                        ..Default::default()
                    });
                    entry.score += rank_weight;
                    entry.terms.insert(term.clone());
                    if entry.evidence.len() < 6 {
                        entry.evidence.push(format!(
                            "'{}' in {} [Slot #{}]",
                            term, a.affliction, slot_rem.slot
                        ));
                    }
                }
            }
        }
    }

    let mut out: Vec<RepertoryCandidate> = acc
        .into_iter()
        .filter_map(|(key, data)| {
            if excl_lower.iter().any(|ex| key.contains(ex)) {
                return None;
            }
            if !must_lower.is_empty() && !must_lower.iter().any(|m| key.contains(m)) {
                return None;
            }
            let display_name = rem_meta
                .get(&key)
                .map(|m| m.0.to_string())
                .unwrap_or_else(|| title_case_key(&key));
            Some(RepertoryCandidate {
                homeo_name: display_name,
                common_name: data.common_name,
                potency: data.potency,
                score: data.score,
                matched_terms: data.terms.into_iter().collect(),
                matched_evidence: data.evidence,
            })
        })
        .collect();

    out.sort_by(|a, b| {
        b.matched_terms
            .len()
            .cmp(&a.matched_terms.len())
            .then_with(|| b.score.cmp(&a.score))
            .then_with(|| a.homeo_name.cmp(&b.homeo_name))
    });
    out.truncate(limit);
    out
}

fn title_case_key(raw: &str) -> String {
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
