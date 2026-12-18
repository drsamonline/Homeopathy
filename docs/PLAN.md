# Plan — Homeopathy Clinical Knowledge Studio

**Repository:** https://github.com/drsamonline/Homeopathy
**Written:** 2026-12-18

## Where it stands

A substantial offline clinical knowledge base — 104 remedies, 145 afflictions, the Organon
digest, twelve monographs — shipped as a Rust binary with the whole dataset compressed inside,
plus a Flask GUI for the same content. The content is the asset. The engineering risk is that the
same interface is served by two implementations, and the clinical risk is that a ranking tool is
mistaken for a prescribing tool.

## Now — this fortnight

1. **Decide the canonical server.** `server.rs` or the Flask app, not both. Keep the other as a
   thin shim that forwards, or delete it. Acceptance: one implementation of every route, and the
   test suite exercising the survivor.
2. **Put provenance in the data.** Add `source`, `edition` and `year` fields to each remedy and
   affliction entry, and surface them in the detail view. Acceptance: the JSON schema validates
   with the fields required, and the UI renders a citation line.
3. **Make the clinical framing explicit in the output.** Every ranked list carries the
   "educational reference, not a prescription" line in the rendered result, not only in the docs.

## Next — one to three months

4. **Reuse the rubric engine you already have.** `repertory-kit` is described as the
   homeopathic repertorisation core: rubric grading and grade-weighted remedy scoring. This repo
   implements the same idea separately. Extract once, consume in both.
5. **Widen the corpus from your own libraries.** `repertory-reader` holds 271,421 rubrics and
   744,394 graded remedy links; `remedy-finder` has 178 remedies and 30,412 graded links from
   Repertorium Publicum 2008. This repo has 104 remedies and 145 afflictions. Decide whether to
   import a larger corpus or stay deliberately curated — and say which in the README.
6. **Case journal depth.** Follow-up dates, reaction grading and a timeline, borrowing the model
   from `case-kit` rather than inventing a second one.

## Later — once the above is green

7. Print-ready case sheets and a materia medica study mode with spaced repetition, modelled on
   `mnemosyne-companion`.
8. An offline Android companion, as `open-materia-medica` already demonstrates.

## What to reuse from your own fleet

- **`repertory-kit`** — rubric grading and grade-weighted scoring. The single most direct reuse
  in the fleet; this repo duplicates it.
- **`repertory-reader`** — 17 repertories, 271,421 rubrics, read straight from open JSON.
- **`remedy-finder`** — 178 remedies, 634 symptoms, 30,412 graded links, single-file PWA.
- **`open-materia-medica`** — 344 remedy portraits in plain language, plus an Android companion.
- **`Repertorium-Publicum`**, **`UniRep`**, **`MATERIA-MEDICA-BUILDER`**,
  **`remedy-relationship-explorer`**, **`app-organon-reader`**, **`mnemosyne-companion`** — the
  rest of the homeopathy shelf. Before adding a feature here, check whether one of these already
  ships it; there is real duplication across this group.
- **`corpus-extendum`** — out-of-copyright books as PDF/EPUB/text, useful for sourcing editions.


## Non-goals

- No prescribing recommendations, no dosage advice presented as clinical guidance.
- No network at runtime; the dataset ships inside the binary.
- No commercial reuse — the PolyForm Noncommercial licence is intentional.

## Definition of done per milestone

A milestone ships when the repo's doc guard passes, `pytest` is green with the compiled binary
present, `cargo test` is green, and any new content entry carries a source and edition.
