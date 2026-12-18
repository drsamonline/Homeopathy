use std::collections::BTreeMap;

use crate::json::JsonValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remedy {
    pub homeo_name: String,
    pub english: String,
    pub potency: String,
    pub affliction: String,
    pub mind: String,
    pub pain: String,
    pub fever: String,
    pub face: String,
    pub eyes: String,
    pub ears: String,
    pub nose: String,
    pub mouth: String,
    pub throat: String,
    pub respiratory: String,
    pub circulatory: String,
    pub abdomen: String,
    pub stool: String,
    pub urine: String,
    pub female: String,
    pub male: String,
    pub back: String,
    pub extremities: String,
    pub skin: String,
    pub modalities: String,
    pub additional: String,
}

impl Remedy {
    pub fn fields(&self) -> [(&'static str, &str); 22] {
        [
            ("Mind / Psych", &self.mind),
            ("Pain", &self.pain),
            ("Fever / Thermals", &self.fever),
            ("Face", &self.face),
            ("Eyes", &self.eyes),
            ("Ears", &self.ears),
            ("Nose", &self.nose),
            ("Mouth", &self.mouth),
            ("Throat", &self.throat),
            ("Respiratory", &self.respiratory),
            ("Circulatory", &self.circulatory),
            ("Abdomen / GI", &self.abdomen),
            ("Stool / Bowel", &self.stool),
            ("Urine", &self.urine),
            ("Female", &self.female),
            ("Male", &self.male),
            ("Back", &self.back),
            ("Extremities", &self.extremities),
            ("Skin", &self.skin),
            ("Modalities", &self.modalities),
            ("Additional Notes", &self.additional),
            ("Associated Afflictions", &self.affliction),
        ]
    }

    pub fn to_json(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("HomeoName".into(), JsonValue::String(self.homeo_name.clone()));
        m.insert("English".into(), JsonValue::String(self.english.clone()));
        m.insert("Potency".into(), JsonValue::String(self.potency.clone()));
        m.insert("Affliction".into(), JsonValue::String(self.affliction.clone()));
        m.insert("Mind".into(), JsonValue::String(self.mind.clone()));
        m.insert("Pain".into(), JsonValue::String(self.pain.clone()));
        m.insert("Fever".into(), JsonValue::String(self.fever.clone()));
        m.insert("Face".into(), JsonValue::String(self.face.clone()));
        m.insert("Eyes".into(), JsonValue::String(self.eyes.clone()));
        m.insert("Ears".into(), JsonValue::String(self.ears.clone()));
        m.insert("Nose".into(), JsonValue::String(self.nose.clone()));
        m.insert("Mouth".into(), JsonValue::String(self.mouth.clone()));
        m.insert("Throat".into(), JsonValue::String(self.throat.clone()));
        m.insert("Respiratory".into(), JsonValue::String(self.respiratory.clone()));
        m.insert("Circulatory".into(), JsonValue::String(self.circulatory.clone()));
        m.insert("Abdomen".into(), JsonValue::String(self.abdomen.clone()));
        m.insert("Stool".into(), JsonValue::String(self.stool.clone()));
        m.insert("Urine".into(), JsonValue::String(self.urine.clone()));
        m.insert("Female".into(), JsonValue::String(self.female.clone()));
        m.insert("Male".into(), JsonValue::String(self.male.clone()));
        m.insert("Back".into(), JsonValue::String(self.back.clone()));
        m.insert("Extremities".into(), JsonValue::String(self.extremities.clone()));
        m.insert("Skin".into(), JsonValue::String(self.skin.clone()));
        m.insert("Modalities".into(), JsonValue::String(self.modalities.clone()));
        m.insert("Additional".into(), JsonValue::String(self.additional.clone()));
        JsonValue::Object(m)
    }

    pub fn to_summary_json(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("homeo_name".into(), JsonValue::String(self.homeo_name.clone()));
        m.insert("english".into(), JsonValue::String(self.english.clone()));
        m.insert("potency".into(), JsonValue::String(self.potency.clone()));
        m.insert("affliction".into(), JsonValue::String(self.affliction.clone()));
        m.insert("modalities".into(), JsonValue::String(self.modalities.clone()));
        JsonValue::Object(m)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AfflictionRemedy {
    pub slot: usize,
    pub homeo_name: String,
    pub common_name: String,
    pub symptom: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Affliction {
    pub affliction: String,
    pub dosage: String,
    pub clinical_note: String,
    pub remedies: Vec<AfflictionRemedy>,
}

impl Affliction {
    pub fn to_json(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("affliction".into(), JsonValue::String(self.affliction.clone()));
        m.insert("dosage".into(), JsonValue::String(self.dosage.clone()));
        if !self.clinical_note.is_empty() {
            m.insert("clinical_note".into(), JsonValue::String(self.clinical_note.clone()));
        }
        let arr = self
            .remedies
            .iter()
            .map(|r| {
                let mut rm = BTreeMap::new();
                rm.insert("slot".into(), JsonValue::Number(r.slot as f64));
                rm.insert("homeo_name".into(), JsonValue::String(r.homeo_name.clone()));
                rm.insert("common_name".into(), JsonValue::String(r.common_name.clone()));
                rm.insert("symptom".into(), JsonValue::String(r.symptom.clone()));
                JsonValue::Object(rm)
            })
            .collect();
        m.insert("remedies".into(), JsonValue::Array(arr));
        JsonValue::Object(m)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganonSection {
    pub section_id: String,
    pub range: String,
    pub title: String,
    pub subtitle: String,
    pub content: String,
}

impl OrganonSection {
    pub fn to_json(&self, include_content: bool) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("section_id".into(), JsonValue::String(self.section_id.clone()));
        m.insert("range".into(), JsonValue::String(self.range.clone()));
        m.insert("title".into(), JsonValue::String(self.title.clone()));
        m.insert("subtitle".into(), JsonValue::String(self.subtitle.clone()));
        if include_content {
            m.insert("content".into(), JsonValue::String(self.content.clone()));
        }
        JsonValue::Object(m)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClinicalArticle {
    pub id: String,
    pub title: String,
    pub category: String,
    pub author: String,
    pub summary: String,
    pub content: String,
}

impl ClinicalArticle {
    pub fn to_json(&self, include_content: bool) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("id".into(), JsonValue::String(self.id.clone()));
        m.insert("title".into(), JsonValue::String(self.title.clone()));
        m.insert("category".into(), JsonValue::String(self.category.clone()));
        m.insert("author".into(), JsonValue::String(self.author.clone()));
        m.insert("summary".into(), JsonValue::String(self.summary.clone()));
        if include_content {
            m.insert("content".into(), JsonValue::String(self.content.clone()));
        }
        JsonValue::Object(m)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClinicalNote {
    pub id: String,
    pub title: String,
    pub date: String,
    pub category: String,
    pub content: String,
}

impl ClinicalNote {
    pub fn to_json(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("id".into(), JsonValue::String(self.id.clone()));
        m.insert("title".into(), JsonValue::String(self.title.clone()));
        m.insert("date".into(), JsonValue::String(self.date.clone()));
        m.insert("category".into(), JsonValue::String(self.category.clone()));
        m.insert("content".into(), JsonValue::String(self.content.clone()));
        JsonValue::Object(m)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatientCase {
    pub id: String,
    pub patient_name: String,
    pub age: String,
    pub gender: String,
    pub contact: String,
    pub occupation: String,
    pub consultation_date: String,
    pub chief_complaint: String,
    pub location_sensation: String,
    pub aggravations: String,
    pub ameliorations: String,
    pub concomitants: String,
    pub exciting_cause: String,
    pub thermal_state: String,
    pub thirst_appetite: String,
    pub cravings_aversions: String,
    pub sleep_dreams: String,
    pub perspiration_discharges: String,
    pub bowel_bladder: String,
    pub temperament: String,
    pub fears_anxieties: String,
    pub consolation_reaction: String,
    pub emotional_stress: String,
    pub memory_concentration: String,
    pub mood_fluctuations: String,
    pub miasm_history: String,
    pub simillimum: String,
    pub potency_schedule: String,
    pub follow_up_notes: String,
    pub status: String,
    pub dietary_guidance: String,
}

impl PatientCase {
    pub fn to_json(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("id".into(), JsonValue::String(self.id.clone()));
        m.insert("patient_name".into(), JsonValue::String(self.patient_name.clone()));
        m.insert("age".into(), JsonValue::String(self.age.clone()));
        m.insert("gender".into(), JsonValue::String(self.gender.clone()));
        m.insert("contact".into(), JsonValue::String(self.contact.clone()));
        m.insert("occupation".into(), JsonValue::String(self.occupation.clone()));
        m.insert("consultation_date".into(), JsonValue::String(self.consultation_date.clone()));
        m.insert("chief_complaint".into(), JsonValue::String(self.chief_complaint.clone()));
        m.insert("location_sensation".into(), JsonValue::String(self.location_sensation.clone()));
        m.insert("aggravations".into(), JsonValue::String(self.aggravations.clone()));
        m.insert("ameliorations".into(), JsonValue::String(self.ameliorations.clone()));
        m.insert("concomitants".into(), JsonValue::String(self.concomitants.clone()));
        m.insert("exciting_cause".into(), JsonValue::String(self.exciting_cause.clone()));
        m.insert("thermal_state".into(), JsonValue::String(self.thermal_state.clone()));
        m.insert("thirst_appetite".into(), JsonValue::String(self.thirst_appetite.clone()));
        m.insert("cravings_aversions".into(), JsonValue::String(self.cravings_aversions.clone()));
        m.insert("sleep_dreams".into(), JsonValue::String(self.sleep_dreams.clone()));
        m.insert("perspiration_discharges".into(), JsonValue::String(self.perspiration_discharges.clone()));
        m.insert("bowel_bladder".into(), JsonValue::String(self.bowel_bladder.clone()));
        m.insert("temperament".into(), JsonValue::String(self.temperament.clone()));
        m.insert("fears_anxieties".into(), JsonValue::String(self.fears_anxieties.clone()));
        m.insert("consolation_reaction".into(), JsonValue::String(self.consolation_reaction.clone()));
        m.insert("emotional_stress".into(), JsonValue::String(self.emotional_stress.clone()));
        m.insert("memory_concentration".into(), JsonValue::String(self.memory_concentration.clone()));
        m.insert("mood_fluctuations".into(), JsonValue::String(self.mood_fluctuations.clone()));
        m.insert("miasm_history".into(), JsonValue::String(self.miasm_history.clone()));
        m.insert("simillimum".into(), JsonValue::String(self.simillimum.clone()));
        m.insert("potency_schedule".into(), JsonValue::String(self.potency_schedule.clone()));
        m.insert("follow_up_notes".into(), JsonValue::String(self.follow_up_notes.clone()));
        m.insert("status".into(), JsonValue::String(self.status.clone()));
        m.insert("dietary_guidance".into(), JsonValue::String(self.dietary_guidance.clone()));
        JsonValue::Object(m)
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        let _ = v.as_object()?;
        let id = v.get_str("id");
        let patient_name = v.get_str("patient_name");
        if id.is_empty() && patient_name.is_empty() {
            return None;
        }
        Some(Self {
            id,
            patient_name,
            age: v.get_str("age"),
            gender: v.get_str("gender"),
            contact: v.get_str("contact"),
            occupation: v.get_str("occupation"),
            consultation_date: v.get_str("consultation_date"),
            chief_complaint: v.get_str("chief_complaint"),
            location_sensation: v.get_str("location_sensation"),
            aggravations: v.get_str("aggravations"),
            ameliorations: v.get_str("ameliorations"),
            concomitants: v.get_str("concomitants"),
            exciting_cause: v.get_str("exciting_cause"),
            thermal_state: v.get_str("thermal_state"),
            thirst_appetite: v.get_str("thirst_appetite"),
            cravings_aversions: v.get_str("cravings_aversions"),
            sleep_dreams: v.get_str("sleep_dreams"),
            perspiration_discharges: v.get_str("perspiration_discharges"),
            bowel_bladder: v.get_str("bowel_bladder"),
            temperament: v.get_str("temperament"),
            fears_anxieties: v.get_str("fears_anxieties"),
            consolation_reaction: v.get_str("consolation_reaction"),
            emotional_stress: v.get_str("emotional_stress"),
            memory_concentration: v.get_str("memory_concentration"),
            mood_fluctuations: v.get_str("mood_fluctuations"),
            miasm_history: v.get_str("miasm_history"),
            simillimum: v.get_str("simillimum"),
            potency_schedule: v.get_str("potency_schedule"),
            follow_up_notes: v.get_str("follow_up_notes"),
            status: v.get_str("status"),
            dietary_guidance: v.get_str("dietary_guidance"),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub source_type: String,
    pub primary_name: String,
    pub secondary_name: String,
    pub matched_field: String,
    pub snippet: String,
}

impl SearchHit {
    pub fn to_json(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("source_type".into(), JsonValue::String(self.source_type.clone()));
        m.insert("primary_name".into(), JsonValue::String(self.primary_name.clone()));
        m.insert("secondary_name".into(), JsonValue::String(self.secondary_name.clone()));
        m.insert("matched_field".into(), JsonValue::String(self.matched_field.clone()));
        m.insert("snippet".into(), JsonValue::String(self.snippet.clone()));
        JsonValue::Object(m)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepertoryCandidate {
    pub homeo_name: String,
    pub common_name: String,
    pub potency: String,
    pub score: u32,
    pub matched_terms: Vec<String>,
    pub matched_evidence: Vec<String>,
}

impl RepertoryCandidate {
    pub fn to_json(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("homeo_name".into(), JsonValue::String(self.homeo_name.clone()));
        m.insert("common_name".into(), JsonValue::String(self.common_name.clone()));
        m.insert("potency".into(), JsonValue::String(self.potency.clone()));
        m.insert("score".into(), JsonValue::Number(self.score as f64));
        m.insert(
            "matched_terms".into(),
            JsonValue::Array(self.matched_terms.iter().cloned().map(JsonValue::String).collect()),
        );
        m.insert(
            "matched_evidence".into(),
            JsonValue::Array(self.matched_evidence.iter().cloned().map(JsonValue::String).collect()),
        );
        JsonValue::Object(m)
    }
}
