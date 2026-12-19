# Sibling note: Homeopathy is the bedside product over content two other repositories already own

**Recorded 2026-12-19 by the fleet's integration plan (P2-20). Owner: DR SOHIL MOMIN.**
**Status: decided — sibling, with one content rule. Re-open only with an ADR.**

## The question

`Homeopathy` was created on 2026-12-18, after the plan's sweep. The fleet already has two
materia-medica surfaces, and the plan already touched one of them in P1-29:

| Repository | What it is | Where it runs |
|---|---|---|
| **MATERIA-MEDICA-BUILDER** | "Build your own materia medica and repertory — offline, private, and yours to export"; P1-29 gave it ranked search over remedies, symptoms and rubrics | Windows, portable exe |
| **open-materia-medica** | the reader: substance → look-alikes → a safety note | Android APK |
| **Homeopathy** | 104 remedies with organ/symptom spheres, 145 clinical conditions with differential slots, a grade-weighted repertoriser, an Organon digest, and a 30-field case-taking wizard with a SQLite journal | Windows, Rust binaries + Flask/SQLite |

Three surfaces, one subject. The question is not "which is best" but **which owns the text**.

## The decision

**Sibling.** They answer three different questions and none of them replaces another:

| Question a person asks | Answer |
|---|---|
| "What do I know about this remedy, and how do I extend it?" | MATERIA-MEDICA-BUILDER |
| "What is this substance, and is it safe?" | open-materia-medica |
| "A patient is in front of me — what do I give, and what did I give last time?" | **Homeopathy** |

`Homeopathy` is the only one of the three with a **case journal and a repertoriser in one place**,
which is the bedside job. That is why it is not merged: the other two would have to grow a patient
record to absorb it, and a patient record in a phone reader is the wrong place for it.

## The content rule — the part that matters

**The remedy and repertory text must have one source, and it is MATERIA-MEDICA-BUILDER's JSON.**

Today `Homeopathy` embeds its datasets in its own binaries. Two repositories holding the same 104
remedies will drift, and the drift will be invisible: a corrected potency here, a reworded modality
there, and the two products quietly disagree about the medicine. That is the same defect class this
plan spent three weeks finding in documents — a claim in one place that nothing checks against the
other.

So, recorded as the condition of this being a sibling rather than a duplicate:

1. **One source.** MATERIA-MEDICA-BUILDER's export is the canonical text; `Homeopathy`'s embedded
   copy is generated from it or checked against it, never hand-edited.
2. **A check that bites.** A test in `Homeopathy` that compares its embedded remedy count and a
   sample of remedy text against the canonical export, and fails on a mismatch. `gate-kit`'s
   `claims` check is the shape to copy: state the number, assert the artefact matches it.
3. **The case journal is this repository's alone.** Patient data never leaves it, and never goes
   into the shared content.

## What would change this decision

MATERIA-MEDICA-BUILDER gaining a repertoriser *and* a case journal — then the two would be one
product with two front ends, and this becomes a merge question rather than a sibling one.
