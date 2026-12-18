(() => {
  const WIZARD_STEPS = [
    {
      title: "Step 1 of 5: Patient Demographics & Profile",
      fields: [
        ["patient_name", "1. Patient Full Name*", "e.g. Ananya Sharma"],
        ["age", "2. Patient Age (Years)", "e.g. 34"],
        ["gender", "3. Gender (Female / Male / Child)", "e.g. Female"],
        ["contact", "4. Contact Number / Email / Address", "Optional"],
        ["occupation", "5. Profession & Daily Occupation", "e.g. Teacher"],
        ["consultation_date", "6. Consultation Date (YYYY-MM-DD)", ""],
      ],
    },
    {
      title: "Step 2 of 5: Chief Complaints & Modalities (L-S-M-C)",
      fields: [
        ["chief_complaint", "1. Chief Presenting Complaint & Onset", "e.g. Pulsating right-sided headache"],
        ["location_sensation", "2. Location & Exact Sensation", "e.g. Burning, stitching, throbbing"],
        ["aggravations", "3. Aggravations (WORSE from)", "e.g. Light, noise, 3 AM, cold wind"],
        ["ameliorations", "4. Ameliorations (BETTER from)", "e.g. Dark room, warmth, pressure"],
        ["concomitants", "5. Concomitants (Accompanying)", "e.g. Nausea during headache"],
        ["exciting_cause", "6. Exciting Cause", "e.g. Cold wind exposure, grief, sun"],
      ],
    },
    {
      title: "Step 3 of 5: Physical Generals & Vital Reactions",
      fields: [
        ["thermal_state", "1. Thermal State (Chilly vs Hot)", "e.g. Chilly, sensitive to drafts"],
        ["thirst_appetite", "2. Thirst & Appetite", "e.g. Frequent small sips / Thirstless"],
        ["cravings_aversions", "3. Food Cravings & Aversions", "e.g. Craves salt, averse to fats"],
        ["sleep_dreams", "4. Sleep Patterns & Dreams", "e.g. Wakes at 3 AM, anxious dreams"],
        ["perspiration_discharges", "5. Perspiration & Discharges", "e.g. Profuse night sweat"],
        ["bowel_bladder", "6. Bowel & Bladder Functions", "e.g. Regular / Constipated"],
      ],
    },
    {
      title: "Step 4 of 5: Mental & Emotional Disposition",
      fields: [
        ["temperament", "1. Emotional Temperament", "e.g. Mild, weeping / Fastidious / Irritable"],
        ["fears_anxieties", "2. Fears & Anxieties", "e.g. Fear of death, dark, solitude"],
        ["consolation_reaction", "3. Reaction to Consolation", "e.g. Better / Worse from sympathy"],
        ["emotional_stress", "4. Past Emotional Stress", "e.g. Grief, mortification"],
        ["memory_concentration", "5. Memory & Concentration", "e.g. Forgetful, mental fatigue"],
        ["mood_fluctuations", "6. Social Behavior & Mood", "e.g. Calm, restless at night"],
      ],
    },
    {
      title: "Step 5 of 5: Miasmatic Assessment & Prescription",
      fields: [
        ["miasm_history", "1. Past History & Miasm (Psora/Sycosis/Syphilis)", "e.g. Psoric background"],
        ["simillimum", "2. Indicated Homeopathic Remedy (Simillimum)", "e.g. Belladonna"],
        ["potency_schedule", "3. Potency & Dosage Schedule", "e.g. 30C twice daily for 3 days"],
        ["follow_up_notes", "4. Clinical Follow-up & Prognosis", "e.g. Follow-up in 14 days"],
        ["status", "5. Case Status (Active / Follow-up / Improving / Resolved)", "Active - Evaluation"],
        ["dietary_guidance", "6. Dietary & Antidote Guidance", "Avoid camphor, mint, coffee"],
      ],
    },
  ];

  const state = {
    config: {},
    remedies: [],
    afflictions: [],
    organon: [],
    articles: [],
    cases: [],
    notes: [],
    organonMode: "organon",
    lastFocusedEl: null,
  };

  const els = {
    chipRemedies: document.getElementById("chip-remedies"),
    chipAfflictions: document.getElementById("chip-afflictions"),
    chipCases: document.getElementById("chip-cases"),
    chipDate: document.getElementById("chip-date"),
    chipTheme: document.getElementById("chip-theme"),
    casesCountHint: document.getElementById("cases-count-hint"),
    materiaStats: document.getElementById("materia-stats"),
    materiaTbody: document.getElementById("materia-tbody"),
    repertoryStats: document.getElementById("repertory-stats"),
    repertoryTbody: document.getElementById("repertory-tbody"),
    repStats: document.getElementById("rep-stats"),
    repTbody: document.getElementById("rep-tbody"),
    organonTbody: document.getElementById("organon-tbody"),
    casesStats: document.getElementById("cases-stats"),
    casesTbody: document.getElementById("cases-tbody"),
    notesStats: document.getElementById("notes-stats"),
    notesTbody: document.getElementById("notes-tbody"),
    readerTitle: document.getElementById("reader-title"),
    readerSubtitle: document.getElementById("reader-subtitle"),
    readerActions: document.getElementById("reader-actions"),
    readerBody: document.getElementById("reader-body"),
    globalQuery: document.getElementById("global-query"),
    splitBody: document.getElementById("split-body"),
    logPanel: document.getElementById("log-panel"),
    btnToggleLog: document.getElementById("btn-toggle-log"),
    activityLog: document.getElementById("activity-log"),
    modal: document.getElementById("action-modal"),
    modalBox: document.querySelector(".modal-box"),
    modalTitle: document.getElementById("modal-title"),
    modalContent: document.getElementById("modal-content"),
    modalFoot: document.getElementById("modal-foot"),
  };

  const VIEW_IDS = ["materia", "repertory", "repertorizer", "organon", "cases", "notes", "reference"];

  function escapeHtml(raw) {
    return String(raw ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function appendLog(line) {
    const stamp = new Date().toLocaleTimeString();
    els.activityLog.textContent = `[${stamp}] ${line}\n${els.activityLog.textContent}`;
  }

  async function apiJson(url, options = {}) {
    const res = await fetch(url, {
      headers: { "Content-Type": "application/json" },
      ...options,
    });
    const data = await res.json();
    return { ok: res.ok, data };
  }

  function switchTab(view) {
    document.querySelectorAll(".tab-btn").forEach((b) => {
      const active = b.getAttribute("data-view") === view;
      b.classList.toggle("active", active);
      b.setAttribute("aria-selected", String(active));
    });
    VIEW_IDS.forEach((id) => {
      document.getElementById(`view-${id}`).hidden = id !== view;
    });
  }

  function applyConfigToUi(cfg) {
    state.config = cfg || {};
    const theme = cfg.theme || "aero-teal";
    const fontSize = cfg.font_size || "13px";
    document.body.setAttribute("data-theme", theme);
    document.documentElement.style.setProperty("--reader-size", fontSize);
    const labelMap = {
      "aero-teal": "Aero Teal",
      "royal-navy": "Royal Navy",
      "emerald-healing": "Emerald",
      "dark-studio": "Dark Studio",
      "antique-parchment": "Parchment",
    };
    els.chipTheme.textContent = labelMap[theme] || theme;
  }

  function setReader(title, subtitle, bodyHtml, actionButtons = []) {
    els.readerTitle.textContent = title;
    els.readerSubtitle.textContent = subtitle;
    els.readerBody.innerHTML = bodyHtml;
    els.readerActions.innerHTML = "";
    actionButtons.forEach((btn) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = btn.primary ? "btn-primary" : "mini-btn";
      b.textContent = btn.label;
      b.addEventListener("click", btn.onClick);
      els.readerActions.appendChild(b);
    });
  }

  function findMateriaMatch(name) {
    const q = String(name || "").trim().toLowerCase();
    if (!q) return null;
    const exact = state.remedies.find((r) => r.homeo_name.toLowerCase() === q || r.english.toLowerCase() === q);
    if (exact) return exact;
    const pref = state.remedies.find((r) => r.homeo_name.toLowerCase().startsWith(q) || r.english.toLowerCase().startsWith(q));
    if (pref) return pref;
    const qWords = q.split(/[^a-z0-9]+/).filter(Boolean);
    if (qWords.length >= 2) {
      return state.remedies.find((r) => {
        const hw = r.homeo_name.toLowerCase().split(/[^a-z0-9]+/).filter(Boolean);
        return hw.length >= 2 && hw[0] === qWords[0] && (hw[1].startsWith(qWords[1]) || qWords[1].startsWith(hw[1]) || (hw[1].length >= 5 && qWords[1].length >= 5 && hw[1].slice(0, 5) === qWords[1].slice(0, 5)));
      }) || null;
    }
    return null;
  }

  function formatSphereHtml(val) {
    const clean = String(val || "").trim();
    if (!clean) return "";
    const parts = clean.split(/;\s*|\n+/).map((p) => p.trim()).filter(Boolean);
    if (parts.length > 1) {
      return `<ul class="sphere-list">${parts.map((p) => `<li>${escapeHtml(p)}</li>`).join("")}</ul>`;
    }
    return `<p>${escapeHtml(clean)}</p>`;
  }

  function formatModalitiesHtml(val) {
    const clean = String(val || "").trim();
    if (!clean) return "";
    const lines = clean.split(/\n+|(?=\bBetter\b|\bWorse\b)/i).map((l) => l.trim()).filter(Boolean);
    const items = lines.map((line) => {
      if (/^worse\b/i.test(line)) {
        return `<div><span class="badge-pill badge-warn">Worse</span> ${escapeHtml(line.replace(/^worse\s*:?\s*/i, ""))}</div>`;
      }
      if (/^better\b/i.test(line)) {
        return `<div><span class="badge-pill badge-good">Better</span> ${escapeHtml(line.replace(/^better\s*:?\s*/i, ""))}</div>`;
      }
      return `<div>${escapeHtml(line)}</div>`;
    });
    return `<div class="modality-box">${items.join("")}</div>`;
  }

  function renderStructuredText(raw) {
    const lines = String(raw || "").replace(/\r\n/g, "\n").split("\n");
    const out = [];
    let inList = false;
    const closeList = () => {
      if (inList) {
        out.push("</ul>");
        inList = false;
      }
    };
    lines.forEach((rawLine) => {
      const line = rawLine.trim();
      if (!line) {
        closeList();
        return;
      }
      if (/^(§\s*\d+|\d+\.\s+[A-Z0-9])/.test(line)) {
        closeList();
        out.push(`<h4 class="reader-h4">${escapeHtml(line)}</h4>`);
        return;
      }
      if (/^(•|-)\s+/.test(line)) {
        if (!inList) {
          out.push('<ul class="sphere-list">');
          inList = true;
        }
        out.push(`<li>${escapeHtml(line.replace(/^(•|-)\s+/, ""))}</li>`);
        return;
      }
      closeList();
      if (line.startsWith('"') && line.endsWith('"')) {
        out.push(`<blockquote class="reader-quote">${escapeHtml(line)}</blockquote>`);
      } else if (line.endsWith(":") && line.length < 72) {
        out.push(`<div class="reader-subhead">${escapeHtml(line)}</div>`);
      } else {
        out.push(`<p>${escapeHtml(line)}</p>`);
      }
    });
    closeList();
    return out.join("");
  }

  async function openRemedy(name) {
    const { ok, data } = await apiJson(`/api/remedy/${encodeURIComponent(name)}`);
    if (!ok || !data.remedy) {
      setReader(`Remedy Lookup: ${name}`, "Not in 104-Remedy Materia Medica", `<div class="reader-section"><p>No standalone Materia Medica monograph exists for <strong>${escapeHtml(name)}</strong>. Use Smart Search below to inspect all Bedside Repertory indications for this remedy.</p><button type="button" class="remedy-pill" id="btn-fallback-search">Search Library for ${escapeHtml(name)}</button></div>`);
      const fb = document.getElementById("btn-fallback-search");
      if (fb) fb.addEventListener("click", () => { els.globalQuery.value = name; runGlobalSearch(); });
      appendLog(`No standalone monograph for '${name}'; offered Smart Search fallback.`);
      return;
    }
    const r = data.remedy;
    const hero = `<div class="reader-hero"><span class="badge-pill">Potency: ${escapeHtml(r.Potency || "6x to 30C")}</span><span><strong>Common Name:</strong> ${escapeHtml(r.English)}</span></div>`;
    const sections = [
      ["Associated Afflictions", r.Affliction],
      ["Mind & Psychological Disposition", r.Mind],
      ["Modalities (Aggravations & Ameliorations)", r.Modalities],
      ["Pain Characteristics", r.Pain],
      ["Fever & Thermals", r.Fever],
      ["Face", r.Face],
      ["Eyes", r.Eyes],
      ["Ears", r.Ears],
      ["Nose", r.Nose],
      ["Mouth", r.Mouth],
      ["Throat", r.Throat],
      ["Respiratory", r.Respiratory],
      ["Circulatory", r.Circulatory],
      ["Abdomen & GI", r.Abdomen],
      ["Stool & Bowel", r.Stool],
      ["Urinary", r.Urine],
      ["Female", r.Female],
      ["Male", r.Male],
      ["Back", r.Back],
      ["Extremities", r.Extremities],
      ["Skin", r.Skin],
      ["Additional Keynotes", r.Additional],
    ];
    const html = hero + sections
      .filter(([, val]) => String(val || "").trim().length > 0)
      .map(([lbl, val]) => {
        const inner = lbl.startsWith("Modalities") ? formatModalitiesHtml(val) : formatSphereHtml(val);
        return `<div class="reader-section"><h3>${escapeHtml(lbl)}</h3>${inner}</div>`;
      })
      .join("");
    setReader(
      `${r.HomeoName} (${r.English})`,
      `Materia Medica Monograph • Recommended Potency: ${r.Potency || "6x to 30C"}`,
      html || "<p>No additional symptom spheres recorded.</p>",
      [
        {
          label: "Prescribe in Case",
          primary: true,
          onClick: () => openCaseWizard({ simillimum: r.HomeoName, potency_schedule: r.Potency || "30C" }),
        },
        {
          label: "Save to Journal",
          primary: false,
          onClick: async () => {
            await apiJson("/api/notes", {
              method: "POST",
              body: JSON.stringify({
                title: `Monograph Study: ${r.HomeoName}`,
                category: "Materia Medica",
                content: `${r.HomeoName} (${r.English}) | Potency: ${r.Potency}\nAfflictions: ${r.Affliction}\nModalities: ${r.Modalities}`,
              }),
            });
            await refreshNotes();
            appendLog(`Saved ${r.HomeoName} summary to Study Journal.`);
          },
        },
      ]
    );
    appendLog(`Opened Materia Medica monograph: ${r.HomeoName}.`);
  }

  async function openAffliction(name) {
    const { ok, data } = await apiJson(`/api/affliction/${encodeURIComponent(name)}`);
    if (!ok || !data.affliction) {
      appendLog(`Affliction '${name}' not found.`);
      return;
    }
    const a = data.affliction;
    const hero = `<div class="reader-hero"><span class="badge-pill">Dosage: ${escapeHtml(a.dosage || "6x to 30C")}</span><span><strong>${escapeHtml((a.remedies || []).length)} Differential Remedies</strong></span></div>`;
    const noteHtml = a.clinical_note
      ? `<div class="reader-section"><h3>Clinical Safety &amp; Advisory Note</h3><div class="modality-box">${escapeHtml(a.clinical_note)}</div></div>`
      : "";
    const remHtml = (a.remedies || [])
      .map(
        (rem) => {
          const matched = findMateriaMatch(rem.homeo_name);
          const btnHtml = matched
            ? `<button type="button" class="remedy-pill" data-open-remedy="${escapeHtml(matched.homeo_name)}">View ${escapeHtml(matched.homeo_name)} Monograph</button>`
            : `<button type="button" class="remedy-pill" data-search-remedy="${escapeHtml(rem.homeo_name)}">Search Repertory for ${escapeHtml(rem.homeo_name)}</button>`;
          return `
        <div class="reader-section">
          <h3>Choice #${escapeHtml(rem.slot)}: ${escapeHtml(rem.homeo_name)} (${escapeHtml(rem.common_name || "Homeopathic Remedy")})</h3>
          ${formatSphereHtml(rem.symptom)}
          ${btnHtml}
        </div>`;
        }
      )
      .join("");
    setReader(
      a.affliction,
      `Bedside Repertory Differential • ${a.dosage || "6x to 30C"}`,
      hero + noteHtml + remHtml,
      [
        {
          label: "New Case for Condition",
          primary: true,
          onClick: () => openCaseWizard({ chief_complaint: a.affliction }),
        },
      ]
    );
    els.readerBody.querySelectorAll("[data-open-remedy]").forEach((btn) => {
      btn.addEventListener("click", () => openRemedy(btn.getAttribute("data-open-remedy")));
    });
    els.readerBody.querySelectorAll("[data-search-remedy]").forEach((btn) => {
      btn.addEventListener("click", () => {
        els.globalQuery.value = btn.getAttribute("data-search-remedy");
        runGlobalSearch();
      });
    });
    appendLog(`Opened Bedside Repertory differential: ${a.affliction}.`);
  }

  function renderMateriaRows(filter = "") {
    const q = filter.trim().toLowerCase();
    const list = q
      ? state.remedies.filter(
          (r) =>
            r.homeo_name.toLowerCase().includes(q) ||
            r.english.toLowerCase().includes(q) ||
            r.affliction.toLowerCase().includes(q)
        )
      : state.remedies;
    els.materiaStats.textContent = `Showing ${list.length} of ${state.remedies.length} Remedies`;
    els.materiaTbody.innerHTML = list
      .map(
        (r) => `
        <tr class="clickable-row" data-remedy="${escapeHtml(r.homeo_name)}">
          <td><strong>${escapeHtml(r.homeo_name)}</strong></td>
          <td>${escapeHtml(r.english)}</td>
          <td class="num">${escapeHtml(r.potency)}</td>
        </tr>`
      )
      .join("") || '<tr><td colspan="3" class="empty-cell">No remedies match filter.</td></tr>';
  }

  function renderRepertoryRows(filter = "") {
    const q = filter.trim().toLowerCase();
    const list = q
      ? state.afflictions.filter((a) => a.affliction.toLowerCase().includes(q))
      : state.afflictions;
    els.repertoryStats.textContent = `Showing ${list.length} of ${state.afflictions.length} Clinical Conditions`;
    els.repertoryTbody.innerHTML = list
      .map(
        (a) => `
        <tr class="clickable-row" data-affliction="${escapeHtml(a.affliction)}">
          <td><strong>${escapeHtml(a.affliction)}</strong></td>
          <td class="num">${(a.remedies || []).length}</td>
          <td class="mono-sub">${escapeHtml(a.dosage)}</td>
        </tr>`
      )
      .join("") || '<tr><td colspan="3" class="empty-cell">No conditions match filter.</td></tr>';
  }

  function renderOrganonOrArticles(filter = "") {
    const q = filter.trim().toLowerCase();
    if (state.organonMode === "organon") {
      const list = q
        ? state.organon.filter((o) => o.title.toLowerCase().includes(q) || o.range.toLowerCase().includes(q) || o.section_id.toLowerCase().includes(q))
        : state.organon;
      els.organonTbody.innerHTML = list
        .map(
          (o) => `
          <tr class="clickable-row" data-organon="${escapeHtml(o.section_id)}">
            <td class="num"><strong>${escapeHtml(o.section_id)}</strong></td>
            <td>${escapeHtml(o.title)}</td>
            <td class="mono-sub">${escapeHtml(o.range)}</td>
          </tr>`
        )
        .join("") || '<tr><td colspan="3" class="empty-cell">No Organon sections match filter.</td></tr>';
    } else {
      const list = q
        ? state.articles.filter((a) => a.title.toLowerCase().includes(q) || a.category.toLowerCase().includes(q) || a.id.toLowerCase().includes(q))
        : state.articles;
      els.organonTbody.innerHTML = list
        .map(
          (a) => `
          <tr class="clickable-row" data-article="${escapeHtml(a.id)}">
            <td class="num"><strong>${escapeHtml(a.id)}</strong></td>
            <td>${escapeHtml(a.title)}</td>
            <td class="mono-sub">${escapeHtml(a.category)}</td>
          </tr>`
        )
        .join("") || '<tr><td colspan="3" class="empty-cell">No articles match filter.</td></tr>';
    }
  }

  async function refreshCases(filter = "") {
    const statusSel = document.getElementById("cases-status-filter");
    const statusVal = statusSel ? statusSel.value : "";
    const params = new URLSearchParams();
    if (filter) params.set("q", filter);
    if (statusVal) params.set("status", statusVal);
    const qs = params.toString() ? `?${params.toString()}` : "";
    const { data } = await apiJson(`/api/cases${qs}`);
    state.cases = data.cases || [];
    els.chipCases.textContent = `Cases: ${state.cases.length}`;
    els.casesCountHint.textContent = `${state.cases.length} case(s) in SQLite`;
    els.casesStats.textContent = `${state.cases.length} Patient Case Dossier(s) stored in local SQLite`;
    if (!state.cases.length) {
      els.casesTbody.innerHTML = '<tr><td colspan="4" class="empty-cell">No patient cases matching filter. Click <strong>New Case Wizard</strong> to record a Hahnemannian intake.</td></tr>';
      return;
    }
    els.casesTbody.innerHTML = state.cases
      .map(
        (c) => `
        <tr class="clickable-row" data-case-id="${escapeHtml(c.id)}">
          <td><strong>${escapeHtml(c.patient_name)}</strong><div class="mono-sub">${escapeHtml(c.consultation_date)} &bull; ${escapeHtml(c.age)} ${escapeHtml(c.gender)}</div></td>
          <td>${escapeHtml(c.chief_complaint)}<div class="mono-sub"><strong>${escapeHtml(c.simillimum || "Pending")}</strong> ${escapeHtml(c.potency_schedule)}</div></td>
          <td>${escapeHtml(c.status)}</td>
          <td>
            <button type="button" class="mini-btn btn-edit-case" data-id="${escapeHtml(c.id)}">Edit</button>
            <button type="button" class="mini-btn btn-del-case" data-id="${escapeHtml(c.id)}">Del</button>
          </td>
        </tr>`
      )
      .join("");
  }

  function formatKvList(pairs) {
    const filled = pairs.filter(([, v]) => String(v || "").trim().length > 0);
    if (!filled.length) return "<p class=\"muted-placeholder\">No entries recorded in this section.</p>";
    return `<ul class="sphere-list">${filled.map(([k, v]) => `<li><strong>${escapeHtml(k)}:</strong> ${escapeHtml(v)}</li>`).join("")}</ul>`;
  }

  function openCaseDossier(caseObj) {
    const blocks = [
      ["Patient Profile", [
        ["Name", caseObj.patient_name],
        ["Age / Gender", [caseObj.age, caseObj.gender].filter(Boolean).join(" / ")],
        ["Consultation Date", caseObj.consultation_date],
        ["Occupation", caseObj.occupation],
        ["Contact", caseObj.contact],
      ]],
      ["1. Chief Complaint & Modalities (L-S-M-C)", [
        ["Chief Complaint", caseObj.chief_complaint],
        ["Location & Sensation", caseObj.location_sensation],
        ["Aggravations (Worse)", caseObj.aggravations],
        ["Ameliorations (Better)", caseObj.ameliorations],
        ["Concomitants", caseObj.concomitants],
        ["Exciting Cause", caseObj.exciting_cause],
      ]],
      ["2. Physical Generals", [
        ["Thermal State", caseObj.thermal_state],
        ["Thirst & Appetite", caseObj.thirst_appetite],
        ["Cravings & Aversions", caseObj.cravings_aversions],
        ["Sleep & Dreams", caseObj.sleep_dreams],
        ["Perspiration & Discharges", caseObj.perspiration_discharges],
        ["Bowel & Bladder", caseObj.bowel_bladder],
      ]],
      ["3. Mental & Emotional Disposition", [
        ["Temperament", caseObj.temperament],
        ["Fears & Anxieties", caseObj.fears_anxieties],
        ["Reaction to Consolation", caseObj.consolation_reaction],
        ["Emotional Stress", caseObj.emotional_stress],
        ["Memory & Concentration", caseObj.memory_concentration],
        ["Mood Fluctuations", caseObj.mood_fluctuations],
      ]],
      ["4. Miasm, Prescription & Follow-up", [
        ["Miasmatic History", caseObj.miasm_history],
        ["Simillimum", caseObj.simillimum],
        ["Potency & Schedule", caseObj.potency_schedule],
        ["Case Status", caseObj.status],
        ["Follow-up Notes", caseObj.follow_up_notes],
        ["Dietary Guidance", caseObj.dietary_guidance],
      ]],
    ];
    const html = blocks
      .map(([h, pairs]) => `<div class="reader-section"><h3>${escapeHtml(h)}</h3>${formatKvList(pairs)}</div>`)
      .join("");
    setReader(
      `Case Dossier: ${caseObj.patient_name}`,
      `ID: ${caseObj.id} • Rx: ${caseObj.simillimum || "Pending"} ${caseObj.potency_schedule || ""}`,
      html,
      [
        { label: "Edit Case", primary: true, onClick: () => openCaseWizard(caseObj) },
      ]
    );
  }

  async function refreshNotes(filter = "") {
    const qParam = filter ? `?q=${encodeURIComponent(filter)}` : "";
    const { data } = await apiJson(`/api/notes${qParam}`);
    state.notes = data.notes || [];
    els.notesStats.textContent = `${state.notes.length} Clinical Study Note(s)`;
    if (!state.notes.length) {
      els.notesTbody.innerHTML = '<tr><td colspan="4" class="empty-cell">No clinical notes recorded.</td></tr>';
      return;
    }
    els.notesTbody.innerHTML = state.notes
      .map(
        (n) => `
        <tr class="clickable-row" data-note-id="${escapeHtml(n.id)}">
          <td><strong>${escapeHtml(n.title)}</strong></td>
          <td>${escapeHtml(n.category)}</td>
          <td class="num">${escapeHtml(n.date)}</td>
          <td>
            <button type="button" class="mini-btn btn-edit-note" data-id="${escapeHtml(n.id)}">Edit</button>
            <button type="button" class="mini-btn btn-del-note" data-id="${escapeHtml(n.id)}">Del</button>
          </td>
        </tr>`
      )
      .join("");
  }

  function closeModal() {
    els.modal.hidden = true;
    els.modalContent.innerHTML = "";
    els.modalFoot.innerHTML = "";
    if (state.lastFocusedEl && typeof state.lastFocusedEl.focus === "function") state.lastFocusedEl.focus();
  }

  function openModal(title, htmlBody, buttons = []) {
    state.lastFocusedEl = document.activeElement;
    els.modalTitle.textContent = title;
    els.modalContent.innerHTML = htmlBody;
    els.modalFoot.innerHTML = "";
    buttons.forEach((btn) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = btn.primary ? "btn-primary" : "mini-btn";
      b.textContent = btn.label;
      b.addEventListener("click", btn.onClick);
      els.modalFoot.appendChild(b);
    });
    const close = document.createElement("button");
    close.type = "button";
    close.className = "mini-btn";
    close.textContent = "Close";
    close.addEventListener("click", closeModal);
    els.modalFoot.appendChild(close);
    els.modal.hidden = false;
    els.modalBox.focus();
  }

  function openCaseWizard(initial = {}) {
    const draft = {
      consultation_date: new Date().toISOString().slice(0, 10),
      potency_schedule: state.config.default_potency || "30C",
      status: "Active - Evaluation",
      ...initial,
    };
    let stepIdx = 0;

    function captureCurrentStep() {
      WIZARD_STEPS[stepIdx].fields.forEach(([key]) => {
        const el = document.getElementById(`wiz-${key}`);
        if (el) draft[key] = el.value.trim();
      });
    }

    function renderStep() {
      const step = WIZARD_STEPS[stepIdx];
      const fieldsHtml = step.fields
        .map(
          ([key, label, ph]) => `
          <label class="cfg-row">${escapeHtml(label)}
            <input type="text" id="wiz-${escapeHtml(key)}" class="text-input" value="${escapeHtml(draft[key] || "")}" placeholder="${escapeHtml(ph)}">
          </label>`
        )
        .join("");
      const body = `<div class="wiz-progress">${escapeHtml(step.title)}</div><div class="wiz-grid">${fieldsHtml}</div>`;
      const btns = [];
      if (stepIdx > 0) {
        btns.push({
          label: "Previous",
          primary: false,
          onClick: () => {
            captureCurrentStep();
            stepIdx -= 1;
            renderStep();
          },
        });
      }
      if (stepIdx < WIZARD_STEPS.length - 1) {
        btns.push({
          label: "Next Step",
          primary: true,
          onClick: () => {
            captureCurrentStep();
            if (stepIdx === 0 && !String(draft.patient_name || "").trim()) {
              appendLog("Patient Full Name is required in Step 1.");
              return;
            }
            stepIdx += 1;
            renderStep();
          },
        });
      } else {
        btns.push({
          label: "Save Case Dossier",
          primary: true,
          onClick: async () => {
            captureCurrentStep();
            if (!String(draft.patient_name || "").trim()) {
              appendLog("Patient Full Name is required.");
              return;
            }
            const { ok, data } = await apiJson("/api/cases", { method: "POST", body: JSON.stringify(draft) });
            if (!ok) {
              appendLog(data.error || "Failed saving patient case.");
              return;
            }
            closeModal();
            await refreshCases();
            switchTab("cases");
            openCaseDossier(data.case);
            appendLog(`Saved patient case: ${data.case.patient_name} (${data.case.id}).`);
          },
        });
      }
      openModal(draft.id ? `Edit Case Dossier (${draft.id})` : "Hahnemannian Case-Taking Wizard", body, btns);
    }

    renderStep();
  }

  async function runGlobalSearch() {
    const q = els.globalQuery.value.trim();
    if (!q) return;
    const { ok, data } = await apiJson(`/api/search?q=${encodeURIComponent(q)}&limit=30`);
    if (!ok) {
      appendLog("Search failed.");
      return;
    }
    const payload = data.data || {};
    const results = payload.results || [];
    const html = results
      .map(
        (h) => `
        <div class="reader-section">
          <h3>[${escapeHtml(h.source_type)}] ${escapeHtml(h.primary_name)} &bull; ${escapeHtml(h.matched_field)}</h3>
          <p>${escapeHtml(h.snippet)}</p>
          ${h.source_type === "Materia Medica" ? `<button type="button" class="remedy-pill" data-open-remedy="${escapeHtml(h.primary_name)}">Open ${escapeHtml(h.primary_name)}</button>` : ""}
          ${h.source_type === "Bedside Repertory" ? `<button type="button" class="remedy-pill" data-open-aff="${escapeHtml(h.primary_name)}">Open ${escapeHtml(h.primary_name)}</button>` : ""}
        </div>`
      )
      .join("");
    setReader(
      `Smart Search: "${q}"`,
      `${results.length} shown (${payload.total_found || 0} total matches across library)`,
      html || "<p>No matching remedies, conditions, aphorisms, or notes found.</p>"
    );
    els.readerBody.querySelectorAll("[data-open-remedy]").forEach((b) =>
      b.addEventListener("click", () => openRemedy(b.getAttribute("data-open-remedy")))
    );
    els.readerBody.querySelectorAll("[data-open-aff]").forEach((b) =>
      b.addEventListener("click", () => openAffliction(b.getAttribute("data-open-aff")))
    );
    appendLog(`Smart search '${q}': ${payload.total_found || 0} match(es).`);
  }

  // Event wiring
  document.querySelectorAll(".tab-btn").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.getAttribute("data-view")));
  });

  document.getElementById("btn-new-case").addEventListener("click", () => openCaseWizard());
  document.getElementById("btn-print-reader").addEventListener("click", () => window.print());

  async function restoreBackupText(text, sourceName) {
    const parsed = JSON.parse(text);
    const { ok, data } = await apiJson("/api/cases/restore", {
      method: "POST",
      body: JSON.stringify({ cases: Array.isArray(parsed) ? parsed : [] }),
    });
    if (ok) {
      closeModal();
      await refreshCases();
      switchTab("cases");
      appendLog(`Restored ${data.restored} patient case(s) from ${sourceName}.`);
    }
  }

  document.getElementById("btn-tile-backup").addEventListener("click", () => {
    openModal(
      "Patient Cases Backup & Restore",
      `<p>Export all SQLite patient cases as JSON or CSV, or select / drag-and-drop a JSON backup file below to restore.</p>
       <div class="drop-zone" id="restore-drop-zone">Drop <code>Homeopathy_Cases_Backup.json</code> here or choose a file below</div>
       <label class="cfg-row">Restore from JSON File
         <input type="file" id="restore-file-input" accept=".json" class="text-input">
       </label>`,
      [
        { label: "Download JSON Backup", primary: true, onClick: () => { window.location.href = "/api/cases/backup.json"; } },
        { label: "Export CSV", primary: false, onClick: () => { window.location.href = "/api/cases/export.csv"; } },
      ]
    );
    const dz = document.getElementById("restore-drop-zone");
    dz.addEventListener("dragover", (e) => { e.preventDefault(); dz.classList.add("drag-over"); });
    dz.addEventListener("dragleave", () => dz.classList.remove("drag-over"));
    dz.addEventListener("drop", async (e) => {
      e.preventDefault();
      dz.classList.remove("drag-over");
      const file = e.dataTransfer && e.dataTransfer.files[0];
      if (!file) return;
      try {
        await restoreBackupText(await file.text(), file.name);
      } catch (err) {
        appendLog(`Restore error: ${err.message}`);
      }
    });
    document.getElementById("restore-file-input").addEventListener("change", async (ev) => {
      const file = ev.target.files[0];
      if (!file) return;
      try {
        await restoreBackupText(await file.text(), file.name);
      } catch (err) {
        appendLog(`Restore error: ${err.message}`);
      }
    });
  });

  document.getElementById("btn-prefs-open").addEventListener("click", async () => {
    const { data } = await apiJson("/api/config");
    const c = data.config || {};
    openModal(
      "Studio Themes, Typography & Preferences",
      `<label class="cfg-row">Visual Theme
         <select id="cfg-theme" class="text-input">
           <option value="aero-teal" ${c.theme === "aero-teal" ? "selected" : ""}>Aero Teal &amp; Glass</option>
           <option value="royal-navy" ${c.theme === "royal-navy" ? "selected" : ""}>Royal Navy Classic</option>
           <option value="emerald-healing" ${c.theme === "emerald-healing" ? "selected" : ""}>Emerald Healing Sanctuary</option>
           <option value="dark-studio" ${c.theme === "dark-studio" ? "selected" : ""}>Dark Modern Studio</option>
           <option value="antique-parchment" ${c.theme === "antique-parchment" ? "selected" : ""}>Antique Parchment Heritage</option>
         </select>
       </label>
       <label class="cfg-row">Reader Typography Size
         <select id="cfg-font" class="text-input">
           <option value="11px" ${c.font_size === "11px" ? "selected" : ""}>11px Compact</option>
           <option value="13px" ${c.font_size === "13px" ? "selected" : ""}>13px Standard Classical</option>
           <option value="15px" ${c.font_size === "15px" ? "selected" : ""}>15px High Legibility</option>
           <option value="17px" ${c.font_size === "17px" ? "selected" : ""}>17px Extra Large Print</option>
         </select>
       </label>
       <label class="cfg-row">Practitioner Name
         <input type="text" id="cfg-practitioner" class="text-input" value="${escapeHtml(c.practitioner || "Dr. Sohil Momin")}">
       </label>
       <label class="cfg-row">Default Potency
         <input type="text" id="cfg-potency" class="text-input" value="${escapeHtml(c.default_potency || "30C")}">
       </label>`,
      [{
        label: "Save Preferences",
        primary: true,
        onClick: async () => {
          const payload = {
            theme: document.getElementById("cfg-theme").value,
            font_size: document.getElementById("cfg-font").value,
            practitioner: document.getElementById("cfg-practitioner").value.trim(),
            default_potency: document.getElementById("cfg-potency").value.trim(),
          };
          const res = await apiJson("/api/config", { method: "POST", body: JSON.stringify(payload) });
          applyConfigToUi(res.data.config);
          closeModal();
          appendLog(`Updated studio preferences (Theme: ${payload.theme}, Font: ${payload.font_size}).`);
        },
      }]
    );
  });

  document.getElementById("btn-doctor").addEventListener("click", async () => {
    const { data } = await apiJson("/api/doctor");
    const d = data.data || {};
    openModal(
      "Homeopathy Studio System Doctor",
      `<div><strong>Version:</strong> ${escapeHtml(d.version)} &bull; <strong>Healthy:</strong> ${d.healthy ? "YES" : "NO"}</div>
       <div><strong>Datasets:</strong> ${d.remedies_loaded} Remedies, ${d.afflictions_loaded} Conditions, ${d.organon_loaded} Organon, ${d.articles_loaded} Articles</div>
       <div><strong>Zero Placeholder Check:</strong> ${d.zero_placeholders ? "PASS" : "FAIL"}</div>
       <div><strong>CLI Data Dir:</strong> <span class="mono-sub">${escapeHtml(d.data_dir)}</span></div>`
    );
  });

  document.getElementById("btn-global-search").addEventListener("click", runGlobalSearch);
  els.globalQuery.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter") {
      ev.preventDefault();
      runGlobalSearch();
    }
  });
  els.globalQuery.addEventListener("input", () => {
    const q = els.globalQuery.value;
    renderMateriaRows(q);
    renderRepertoryRows(q);
    renderOrganonOrArticles(q);
    refreshCases(q);
    refreshNotes(q);
  });

  document.getElementById("repertorize-form").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const terms = document.getElementById("rep-terms").value.trim();
    const must = document.getElementById("rep-must").value.split(",").map((s) => s.trim()).filter(Boolean);
    const exclude = document.getElementById("rep-exclude").value.split(",").map((s) => s.trim()).filter(Boolean);
    const { ok, data } = await apiJson("/api/repertorize", {
      method: "POST",
      body: JSON.stringify({ terms, must, exclude, limit: 20 }),
    });
    if (!ok) {
      appendLog(data.error || "Repertorization failed.");
      return;
    }
    const candidates = (data.data || {}).candidates || [];
    els.repStats.textContent = `${candidates.length} ranked differential remedy candidate(s)`;
    els.repTbody.innerHTML = candidates
      .map(
        (c, idx) => `
        <tr class="clickable-row" data-remedy="${escapeHtml(c.homeo_name)}">
          <td class="num">#${idx + 1}</td>
          <td><strong>${escapeHtml(c.homeo_name)}</strong><div class="mono-sub">${escapeHtml(c.common_name)}</div></td>
          <td class="num">${(c.matched_terms || []).length}</td>
          <td class="num"><strong>${escapeHtml(c.score)}</strong></td>
          <td class="num">${escapeHtml(c.potency)}</td>
        </tr>`
      )
      .join("") || '<tr><td colspan="5" class="empty-cell">No remedies matched those terms.</td></tr>';
    if (candidates.length) {
      const topHtml = candidates
        .slice(0, 6)
        .map(
          (c, i) => {
            const matched = findMateriaMatch(c.homeo_name);
            const btn = matched
              ? `<button type="button" class="remedy-pill" data-open-remedy="${escapeHtml(matched.homeo_name)}">Open ${escapeHtml(matched.homeo_name)} Monograph</button>`
              : `<button type="button" class="remedy-pill" data-search-remedy="${escapeHtml(c.homeo_name)}">Search Repertory for ${escapeHtml(c.homeo_name)}</button>`;
            return `
          <div class="reader-section">
            <h3>#${i + 1} ${escapeHtml(c.homeo_name)} (Score ${escapeHtml(c.score)} &bull; ${(c.matched_terms || []).length} term(s))</h3>
            <p>${escapeHtml((c.matched_evidence || []).join("\n"))}</p>
            ${btn}
          </div>`;
          }
        )
        .join("");
      setReader("Differential Repertorisation Matrix", `Query: ${terms}`, topHtml);
      els.readerBody.querySelectorAll("[data-open-remedy]").forEach((b) =>
        b.addEventListener("click", () => openRemedy(b.getAttribute("data-open-remedy")))
      );
      els.readerBody.querySelectorAll("[data-search-remedy]").forEach((b) =>
        b.addEventListener("click", () => {
          els.globalQuery.value = b.getAttribute("data-search-remedy");
          runGlobalSearch();
        })
      );
    }
    appendLog(`Repertorized [${terms}] -> ${candidates.length} ranked remedies.`);
  });

  document.getElementById("sub-organon-btn").addEventListener("click", () => {
    state.organonMode = "organon";
    document.getElementById("sub-organon-btn").classList.add("active-sub");
    document.getElementById("sub-articles-btn").classList.remove("active-sub");
    renderOrganonOrArticles();
  });
  document.getElementById("sub-articles-btn").addEventListener("click", () => {
    state.organonMode = "articles";
    document.getElementById("sub-articles-btn").classList.add("active-sub");
    document.getElementById("sub-organon-btn").classList.remove("active-sub");
    renderOrganonOrArticles();
  });

  els.materiaTbody.addEventListener("click", (ev) => {
    const row = ev.target.closest("[data-remedy]");
    if (row) openRemedy(row.getAttribute("data-remedy"));
  });
  els.repTbody.addEventListener("click", (ev) => {
    const row = ev.target.closest("[data-remedy]");
    if (row) openRemedy(row.getAttribute("data-remedy"));
  });
  els.repertoryTbody.addEventListener("click", (ev) => {
    const row = ev.target.closest("[data-affliction]");
    if (row) openAffliction(row.getAttribute("data-affliction"));
  });
  async function openOrganonSection(id) {
    const idx = state.organon.findIndex((o) => o.section_id === id);
    const { data } = await apiJson(`/api/organon/${encodeURIComponent(id)}`);
    const s = data.section || {};
    const nav = [];
    if (idx > 0) {
      const prevId = state.organon[idx - 1].section_id;
      nav.push({ label: `← ${prevId}`, primary: false, onClick: () => openOrganonSection(prevId) });
    }
    if (idx >= 0 && idx + 1 < state.organon.length) {
      const nextId = state.organon[idx + 1].section_id;
      nav.push({ label: `${nextId} →`, primary: true, onClick: () => openOrganonSection(nextId) });
    }
    setReader(
      `${s.section_id}: ${s.title}`,
      `Organon of Medicine (6th Edition) • ${s.range} • ${s.subtitle || ""}`,
      `<div class="reader-section">${renderStructuredText(s.content)}</div>`,
      nav
    );
  }

  async function openClinicalArticle(id) {
    const idx = state.articles.findIndex((a) => a.id === id);
    const { data } = await apiJson(`/api/articles/${encodeURIComponent(id)}`);
    const a = data.article || {};
    const nav = [];
    if (idx > 0) {
      const prevId = state.articles[idx - 1].id;
      nav.push({ label: `← ${prevId}`, primary: false, onClick: () => openClinicalArticle(prevId) });
    }
    if (idx >= 0 && idx + 1 < state.articles.length) {
      const nextId = state.articles[idx + 1].id;
      nav.push({ label: `${nextId} →`, primary: true, onClick: () => openClinicalArticle(nextId) });
    }
    setReader(
      `${a.id}: ${a.title}`,
      `${a.category} • ${a.author}`,
      `<div class="reader-hero"><strong>Executive Summary:</strong> ${escapeHtml(a.summary)}</div><div class="reader-section">${renderStructuredText(a.content)}</div>`,
      nav
    );
  }

  document.querySelectorAll(".rep-preset").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.getElementById("rep-terms").value = btn.getAttribute("data-terms") || "";
      document.getElementById("repertorize-form").dispatchEvent(new Event("submit"));
    });
  });

  const statusFilterEl = document.getElementById("cases-status-filter");
  if (statusFilterEl) {
    statusFilterEl.addEventListener("change", () => refreshCases(els.globalQuery.value));
  }

  els.organonTbody.addEventListener("click", async (ev) => {
    const orgRow = ev.target.closest("[data-organon]");
    if (orgRow) {
      await openOrganonSection(orgRow.getAttribute("data-organon"));
      return;
    }
    const artRow = ev.target.closest("[data-article]");
    if (artRow) {
      await openClinicalArticle(artRow.getAttribute("data-article"));
    }
  });

  els.casesTbody.addEventListener("click", async (ev) => {
    const delBtn = ev.target.closest(".btn-del-case");
    if (delBtn) {
      ev.stopPropagation();
      const id = delBtn.getAttribute("data-id");
      await apiJson(`/api/cases/${encodeURIComponent(id)}`, { method: "DELETE" });
      await refreshCases();
      appendLog(`Deleted patient case ${id}.`);
      return;
    }
    const editBtn = ev.target.closest(".btn-edit-case");
    if (editBtn) {
      ev.stopPropagation();
      const id = editBtn.getAttribute("data-id");
      const found = state.cases.find((c) => c.id === id);
      if (found) openCaseWizard(found);
      return;
    }
    const row = ev.target.closest("[data-case-id]");
    if (row) {
      const found = state.cases.find((c) => c.id === row.getAttribute("data-case-id"));
      if (found) openCaseDossier(found);
    }
  });

  document.getElementById("note-form").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const title = document.getElementById("note-title").value.trim();
    const category = document.getElementById("note-cat").value.trim();
    const content = document.getElementById("note-content").value.trim();
    const { ok, data } = await apiJson("/api/notes", { method: "POST", body: JSON.stringify({ title, category, content }) });
    if (!ok) {
      appendLog(data.error || "Failed adding note.");
      return;
    }
    document.getElementById("note-title").value = "";
    document.getElementById("note-content").value = "";
    await refreshNotes();
    appendLog(`Added clinical note: ${data.note.title}.`);
  });

  document.getElementById("btn-notes-dedupe").addEventListener("click", async () => {
    const { data } = await apiJson("/api/notes/dedupe", { method: "POST" });
    await refreshNotes();
    appendLog(`Deduplicated study journal: removed ${data.removed || 0} duplicate(s).`);
  });

  els.notesTbody.addEventListener("click", async (ev) => {
    const editBtn = ev.target.closest(".btn-edit-note");
    if (editBtn) {
      ev.stopPropagation();
      const id = editBtn.getAttribute("data-id");
      const note = state.notes.find((item) => item.id === id);
      if (!note) return;
      openModal(
        "Edit Clinical Study Note",
        `<label class="cfg-row">Title<input type="text" id="edit-note-title" class="text-input" value="${escapeHtml(note.title)}"></label>
         <label class="cfg-row">Category<input type="text" id="edit-note-cat" class="text-input" value="${escapeHtml(note.category)}"></label>
         <label class="cfg-row">Content<textarea id="edit-note-content" class="text-input" rows="6">${escapeHtml(note.content)}</textarea></label>`,
        [{
          label: "Save Changes",
          primary: true,
          onClick: async () => {
            const payload = {
              title: document.getElementById("edit-note-title").value.trim(),
              category: document.getElementById("edit-note-cat").value.trim(),
              content: document.getElementById("edit-note-content").value.trim(),
            };
            const { ok, data } = await apiJson(`/api/notes/${encodeURIComponent(id)}`, { method: "PUT", body: JSON.stringify(payload) });
            if (ok) {
              closeModal();
              await refreshNotes(els.globalQuery.value);
              setReader(data.note.title, `${data.note.category} • ${data.note.date}`, `<div class="reader-section">${renderStructuredText(data.note.content)}</div>`);
              appendLog(`Updated study note: ${data.note.title}.`);
            }
          },
        }]
      );
      return;
    }
    const delBtn = ev.target.closest(".btn-del-note");
    if (delBtn) {
      ev.stopPropagation();
      const id = delBtn.getAttribute("data-id");
      await apiJson(`/api/notes/${encodeURIComponent(id)}`, { method: "DELETE" });
      await refreshNotes(els.globalQuery.value);
      appendLog(`Deleted note ${id}.`);
      return;
    }
    const row = ev.target.closest("[data-note-id]");
    if (row) {
      const n = state.notes.find((item) => item.id === row.getAttribute("data-note-id"));
      if (n) setReader(n.title, `${n.category} • ${n.date}`, `<div class="reader-section">${renderStructuredText(n.content)}</div>`);
    }
  });

  document.getElementById("reference-tbody").addEventListener("click", async (ev) => {
    const row = ev.target.closest("[data-ref]");
    if (!row) return;
    const key = row.getAttribute("data-ref");
    const { data } = await apiJson("/api/reference");
    const doc = ((data.documents || {})[key]) || {};
    setReader(doc.title || key, doc.author || "Dr. Sohil Momin", `<div class="reader-section">${renderStructuredText(doc.content || "")}</div>`);
  });

  function setLogVisible(visible) {
    els.logPanel.hidden = !visible;
    els.splitBody.classList.toggle("with-log", visible);
    els.btnToggleLog.classList.toggle("active-sub", visible);
    els.btnToggleLog.setAttribute("aria-pressed", String(visible));
  }

  els.btnToggleLog.addEventListener("click", () => setLogVisible(els.logPanel.hidden));
  document.getElementById("btn-close-log").addEventListener("click", () => setLogVisible(false));
  document.getElementById("btn-clear-log").addEventListener("click", () => { els.activityLog.textContent = "Log cleared."; });
  document.getElementById("modal-close").addEventListener("click", closeModal);
  document.addEventListener("keydown", (ev) => {
    if ((ev.ctrlKey && ev.key.toLowerCase() === "k") || (ev.key === "/" && document.activeElement.tagName !== "INPUT" && document.activeElement.tagName !== "TEXTAREA")) {
      ev.preventDefault();
      els.globalQuery.focus();
      els.globalQuery.select();
    } else if (ev.key === "Escape") {
      if (!els.modal.hidden) closeModal();
      else if (!els.logPanel.hidden) setLogVisible(false);
    }
  });

  async function init() {
    const [cfgRes, statusRes, remRes, affRes, orgRes, artRes] = await Promise.all([
      apiJson("/api/config"),
      apiJson("/api/status"),
      apiJson("/api/remedies"),
      apiJson("/api/afflictions"),
      apiJson("/api/organon"),
      apiJson("/api/articles"),
    ]);
    applyConfigToUi(cfgRes.data.config || {});
    const st = statusRes.data.data || {};
    els.chipRemedies.textContent = `Remedies: ${st.remedies_count || 104}`;
    els.chipAfflictions.textContent = `Conditions: ${st.afflictions_count || 145}`;
    els.chipDate.textContent = `Date: ${st.today || new Date().toISOString().slice(0, 10)}`;

    state.remedies = remRes.data.remedies || [];
    state.afflictions = affRes.data.afflictions || [];
    state.organon = orgRes.data.sections || [];
    state.articles = artRes.data.articles || [];

    renderMateriaRows();
    renderRepertoryRows();
    renderOrganonOrArticles();
    await Promise.all([refreshCases(), refreshNotes()]);
    if (state.remedies.length) {
      await openRemedy(state.remedies[0].homeo_name);
    }
  }

  init();
})();
