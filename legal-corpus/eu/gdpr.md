# Regulation (EU) 2016/679 (GDPR) — EU

> Project-agnostic legal citation notes, kept in the seed's legal corpus
> (`legal-corpus/README.md`). Orientation for citing this regulation — verified
> against the sources stated **per entry**; confirm currency before relying on
> any entry for a consequential determination. Entry contract: `../_schema.md`.

**Instrument kind:** `regulation` (directly applicable; no transposition needed
for the provisions recorded here).
**Instrument:** Regulation (EU) 2016/679 of the European Parliament and of the
Council of 27 April 2016 on the protection of natural persons with regard to the
processing of personal data and on the free movement of such data (General Data
Protection Regulation).
**Official URL:** https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679
· official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
**Legal status (whole instrument):** `in force` · **verified 2026-07-31**, with
further entries verified **2026-08-05**, **2026-09-22**, **2026-10-14** and **2026-11-11** (see
each entry).

---

## Read this before citing anything on this page

**This page does not have one provenance. Grade per entry — never per page.**

Most entries were re-derived from the full EUR-Lex GDPR text (EN and IT)
retrieved by routing `curl` through the `r.jina.ai` read-only rendering proxy
(the schema requires naming the proxy for any `proxy-sourced` grade). The page
is therefore **split into five provenance groups**, and flattening it back to a
single banner would be the exact falsification `../_schema.md` rule 4 forbids:

| Group | Provenance | Quotable? |
|---|---|---|
| **Group A** — Arts. 5, 6, 9, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 24, 25, 28, 30, 32, 33, 34, 35, 36, 44, 45, 46, 47, 77, 82 | `proxy-sourced` from EUR-Lex | **Only where the entry's own `text_form` says `verbatim`** and its `text` carries the quoted wording. Group A is a *provenance* group, not a promise of quotability: some Group A entries record a `normalized summary` instead, and those may never be quoted. **Read the entry's `text_form`. Never quote from this row.** |
| **Group B** — Arts. 4, 7, 49 | `mirror-corroborated` from a site republishing the OJ text, `text_form: normalized summary` | **No** — cite substance and id only |
| **Group C** — Art. 42 | `secondary-corroborated` from an unofficial consolidation | **No**, and weakest on the page |
| **Group D** — Arts. 11, 12, 87, 88 and Recital 26 | `primary-fetched` direct from the Publications Office of the European Union; for the articles both editions were read and compared, for the recital the act as adopted and the corrigendum (a consolidated text carries no recitals) | **Yes**, as a quotation |
| **Group E** — Arts. 2, 4(1), 4(2), 4(4), 4(5), 4(12), 6(4), 14(5), 23(1), 89(1) | `primary-fetched` direct from the Publications Office (CELLAR), EN and IT, the act as adopted and the consolidated text, fetched 2026-11-11 and compared line by line. **UNREVIEWED: not reviewed by a human** (admitted into the corpus on the owner's decision of 2026-11-11 on that footing) | **Yes**, as a quotation |

Consequences, which are not negotiable:

- **A proxy is not the official source.** Group A is `proxy-sourced`, not
  `primary-fetched`. The publisher's direct endpoints were re-probed in the same
  pass and still returned HTTP 202 with a WAF challenge action header and an
  empty body. Do not write Group A up as primary.
- **Group B and C may never be presented as quotations.** Cite the substance and
  the entry id.
- Upgrading anything here to `primary-fetched` requires a new retrieval of the
  OJ text itself, recorded with its own date.
- **A direct route to the publisher now exists, and Group A has not been
  re-derived through it.** The `eur-lex.europa.eu` front end was re-probed on
  2026-09-22 and still refuses non-browser clients (HTTP 202, an
  `x-amzn-waf-action: challenge` header, empty body). The Publications Office's
  own CELLAR resource endpoint at `publications.europa.eu`, which is the same
  publisher rather than a proxy, answers a plain content-negotiated request and
  served both editions of this Regulation in that pass — the route Group D was
  fetched through. That is an opportunity, not an upgrade: every Group A grade
  stands until the entry is re-read from this route and re-recorded with its own
  date. On **2026-10-14** the `eur-lex.europa.eu` front end itself served the
  full HTML render of `32016R0679` to a plain `curl` (HTTP 200, no challenge
  header), and its Arts. 11, 12, 87 and 88 matched the CELLAR text; a block
  recorded on one date is re-probed, never inherited.

**A retrieval lesson worth more than any single entry.** A summarizing
`WebFetch`-style fetch of the *same* proxied URL truncated this ~360 KB document
before reaching the articles and reported "articles not present" — a **false
negative produced by the tool, not by the source or the proxy**. `curl` the
proxied URL to a file and read it directly for anything beyond a few pages.

## Entry index (navigation only — read the entry for status and caveats)

**Grade column:** `D` = primary-fetched direct from the publisher · `P` =
proxy-sourced/verbatim · `M` = mirror-corroborated summary · `S` =
secondary-corroborated.

| id | provision | topic | Grade |
|---|---|---|---|
| `gdpr-art-2` | Art. 2 | material scope | D |
| `gdpr-art-4-1` | Art. 4(1) | definition — personal data | D |
| `gdpr-art-4-2` | Art. 4(2) | definition — processing | D |
| `gdpr-art-4-4` | Art. 4(4) | definition — profiling | D |
| `gdpr-art-4-5` | Art. 4(5) | definition — pseudonymisation | D |
| `gdpr-art-4-7` | Art. 4(7) | definition — controller | M |
| `gdpr-art-4-8` | Art. 4(8) | definition — processor | M |
| `gdpr-art-4-11` | Art. 4(11) | definition — consent | M |
| `gdpr-art-4-12` | Art. 4(12) | definition — personal data breach | D |
| `gdpr-recital-26` | Recital 26 | **identifiability, pseudonymised and anonymous data** | D |
| `gdpr-art-5-1-a` | Art. 5(1)(a) | lawfulness, fairness, transparency | P |
| `gdpr-art-5-1-b` | Art. 5(1)(b) | purpose limitation | P |
| `gdpr-art-5-1-c` | Art. 5(1)(c) | data minimisation | P |
| `gdpr-art-5-1-d` | Art. 5(1)(d) | accuracy | P |
| `gdpr-art-5-1-e` | Art. 5(1)(e) | storage limitation | P |
| `gdpr-art-5-1-f` | Art. 5(1)(f) | integrity and confidentiality | P |
| `gdpr-art-5-2` | Art. 5(2) | accountability | P |
| `gdpr-art-6-1-a` | Art. 6(1)(a) | lawfulness — consent | P |
| `gdpr-art-6-1-b` | Art. 6(1)(b) | lawfulness — contract necessity | P |
| `gdpr-art-6-1-f` | Art. 6(1)(f) | lawfulness — legitimate interests | P |
| `gdpr-art-6-4` | Art. 6(4) | compatibility of further processing | D |
| `gdpr-art-7-1` | Art. 7(1) | demonstrable consent | M |
| `gdpr-art-9` | Art. 9(1)–(2) | **special categories — prohibition + derogations** | P |
| `gdpr-art-11` | Art. 11 | processing which does not require identification | D |
| `gdpr-art-12` | Art. 12 | **modalities of the rights — the one-month response limit** | D |
| `gdpr-art-13` | Art. 13 | **information duty — data collected from the data subject** | P |
| `gdpr-art-14` | Art. 14 | information duty — data not obtained from the data subject | P |
| `gdpr-art-14-5` | Art. 14(5) | information duty — the exceptions | D |
| `gdpr-art-15` | Art. 15 | **right of access** | P |
| `gdpr-art-16` | Art. 16 | right to rectification | P |
| `gdpr-art-17-1` | Art. 17(1) | right to erasure — **six** grounds | P |
| `gdpr-art-17-3-b` | Art. 17(3)(b) | erasure exemption — legal obligation | M |
| `gdpr-art-18` | Art. 18 | right to restriction of processing | P |
| `gdpr-art-19` | Art. 19 | notification of rectification/erasure/restriction | P |
| `gdpr-art-20` | Art. 20 | **right to data portability — basis-gated** | P |
| `gdpr-art-21` | Art. 21 | right to object | P |
| `gdpr-art-22` | Art. 22 | **automated individual decision-making incl. profiling** | P |
| `gdpr-art-23-1` | Art. 23(1) | restrictions by Union or Member State law — the objectives | D |
| `gdpr-art-24` | Art. 24 | responsibility of the controller | P |
| `gdpr-art-25-1` | Art. 25(1) | data protection by design | P |
| `gdpr-art-25-2` | Art. 25(2) | data protection by default | P |
| `gdpr-art-28-1` | Art. 28(1) | processor selection guarantees | P |
| `gdpr-art-28-3-a` | Art. 28(3)(a) | processor acts on documented instructions | P |
| `gdpr-art-28-3-b` | Art. 28(3)(b) | processor staff confidentiality | P |
| `gdpr-art-28-3-c` | Art. 28(3)(c) | security measures per Art. 32 | P |
| `gdpr-art-28-3-d` | Art. 28(3)(d) | engaging another processor | P |
| `gdpr-art-28-3-e` | Art. 28(3)(e) | assisting the controller with data-subject rights | P |
| `gdpr-art-28-3-f` | Art. 28(3)(f) | assistance with compliance — Arts. 32–36 | P |
| `gdpr-art-28-3-g` | Art. 28(3)(g) | return or deletion at end of services | P |
| `gdpr-art-28-3-h` | Art. 28(3)(h) | audit and inspection right | P |
| `gdpr-art-30-1` | Art. 30(1)–(2) | records of processing activities | P |
| `gdpr-art-30-5` | Art. 30(5) | records — the 250-employee carve-out | P |
| `gdpr-art-32-1-b` | Art. 32(1)(b) | security — CIA + resilience | P |
| `gdpr-art-32-4` | Art. 32(4) | processing only on instructions | P |
| `gdpr-art-33-1` | Art. 33(1) | breach notification to the authority | P |
| `gdpr-art-33-3` | Art. 33(3) | **what a breach notification must contain** | P |
| `gdpr-art-33-5` | Art. 33(5) | internal breach register | P |
| `gdpr-art-34` | Art. 34 | **breach communication to the data subject** | P |
| `gdpr-art-35-1-3` | Art. 35(1), 35(3) | DPIA — trigger and mandatory cases | P |
| `gdpr-art-35-4` | Art. 35(4) | the authority's own DPIA list | P |
| `gdpr-art-36` | Art. 36 | **prior consultation of the supervisory authority** | P |
| `gdpr-art-42` | Art. 42 | certification mechanisms | S |
| `gdpr-art-44` | Art. 44 | transfers — general principle | P |
| `gdpr-art-45` | Art. 45 | transfers — adequacy decision | P |
| `gdpr-art-46-1-2c` | Art. 46(1), 46(2)(c) | transfers — safeguards / SCCs | P |
| `gdpr-art-47` | Art. 47 | transfers — binding corporate rules | P |
| `gdpr-art-49-1` | Art. 49(1) | transfers — derogations | M |
| `gdpr-art-77` | Art. 77 | right to lodge a complaint | P |
| `gdpr-art-82` | Art. 82 | right to compensation and liability | P |
| `gdpr-art-87` | Art. 87 | **national identification number — a Member State enabling clause** | D |
| `gdpr-art-88` | Art. 88 | **employment context — a Member State enabling clause** | D |
| `gdpr-art-89-1` | Art. 89(1) | safeguards for archiving, research and statistical purposes | D |

Standing fields, identical on every **Group A** entry below unless the entry
says otherwise:

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*. **Page-wide:**
  every entry below cites this one instrument, in Groups A, B and C alike, so an
  entry that does not restate it inherits it from here.
- **official_url:** the CELEX / ELI links at the top of this page.
- **consulted:** direct `curl` through the `r.jina.ai` read-only rendering proxy
  against the full EUR-Lex GDPR document — **verification_grade:**
  `proxy-sourced`.
- **language_version:** English (Italian additionally captured for Arts. 13, 14,
  15, 20), **original OJ text as published**. The consolidated edition is CELEX
  `02016R0679-20160504`, and the Publications Office index, queried on
  2026-10-14, lists no later consolidation and no amending act. The one
  correction the consolidated header records is the Corrigendum at OJ L 127, 23.5.2018, p. 2 (CELEX
  `32016R0679R(02)`), **read in full from CELLAR on 2026-10-14**: it corrects
  recital 71 and Arts. 37(1)(c), 41(3) and (5), 42(7), 43(3) and (6), 57(1)(p),
  64(1)(c) and (6)–(8), 65(1)(a), 69(2) and 70(1)(l), (o) and (p), and nothing
  else. No Group A article is among them, so original and consolidated wording
  coincide for every Group A entry; the grade stays `proxy-sourced` all the same
  (`../_schema.md`, "The amendment trap"). This list is the page's single home
  for the corrigendum's reach; entries point here. · **verified:** 2026-07-31 ·
  **legal_status:** `in force`.

Standing fields for **Group B**: **verification_grade:**
`mirror-corroborated` from a site republishing the OJ text;
**language_version:** Italian, OJ text as republished by the mirror;
**verified:** 2026-07-31; **legal_status:** `in force`.

Where an entry states any of these fields inline, **the entry's own value wins.**

---

## Definitions

### `gdpr-art-2`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 2, "Material scope" / "Ambito di applicazione
  materiale", paragraphs 1–4
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > 1. This Regulation applies to the processing of personal data wholly or partly by automated means and to the processing other than by automated means of personal data which form part of a filing system or are intended to form part of a filing system.
  > 2. This Regulation does not apply to the processing of personal data:
  > (a) in the course of an activity which falls outside the scope of Union law;
  > (b) by the Member States when carrying out activities which fall within the scope of Chapter 2 of Title V of the TEU;
  > (c) by a natural person in the course of a purely personal or household activity;
  > (d) by competent authorities for the purposes of the prevention, investigation, detection or prosecution of criminal offences or the execution of criminal penalties, including the safeguarding against and the prevention of threats to public security.
  > 3. For the processing of personal data by the Union institutions, bodies, offices and agencies, Regulation (EC) No 45/2001 applies. Regulation (EC) No 45/2001 and other Union legal acts applicable to such processing of personal data shall be adapted to the principles and rules of this Regulation in accordance with Article 98.
  > 4. This Regulation shall be without prejudice to the application of Directive 2000/31/EC, in particular of the liability rules of intermediary service providers in Articles 12 to 15 of that Directive.
- **official_url:** act as adopted, OJ L 119, 4.5.2016, p. 1:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated text:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English, **consolidated** text (header
  `04.05.2016 — 000.002`; what the date denotes is not stated in the file),
  compared with the **original** OJ text: identical wording, line by line. The
  Italian text was fetched too but is not transcribed here.
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** Para. 3 names Regulation (EC) No 45/2001 as the text reads in both editions; whether that reference has since been affected by a later act is `not recorded` here. The CJEU's reading of Art. 2(1)–(2) in one case is `cjeu-c-180-21` (`../case-law/index.md`).

### `gdpr-art-4-1`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 4, point (1), "personal data" / punto 1, «dato
  personale»
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > (1) ‘personal data’ means any information relating to an identified or identifiable natural person (‘data subject’); an identifiable natural person is one who can be identified, directly or indirectly, in particular by reference to an identifier such as a name, an identification number, location data, an online identifier or to one or more factors specific to the physical, physiological, genetic, mental, economic, cultural or social identity of that natural person;
- **text (IT, verbatim):**

  > 1) «dato personale» : qualsiasi informazione riguardante una persona fisica identificata o identificabile («interessato»); si considera identificabile la persona fisica che può essere identificata, direttamente o indirettamente, con particolare riferimento a un identificativo come il nome, un numero di identificazione, dati relativi all'ubicazione, un identificativo online o a uno o più elementi caratteristici della sua identità fisica, fisiologica, genetica, psichica, economica, culturale o sociale;
- **official_url:** act as adopted:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN and IT) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN and IT). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file of its language — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English and Italian, **consolidated** text (headers EN
  `04.05.2016 — 000.002`, IT `04.05.2016 — 000.003`), compared with the
  **original** OJ text: identical wording in both languages.
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** The interpretive companion on identifiability is the recital `gdpr-recital-26`, which is not an operative provision. The 2016 CJEU precedent on dynamic IP addresses, decided under the predecessor Directive, is `cjeu-c-582-14-breyer`.

### `gdpr-art-4-2`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 4, point (2), "processing" / punto 2, «trattamento»
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > (2) ‘processing’ means any operation or set of operations which is performed on personal data or on sets of personal data, whether or not by automated means, such as collection, recording, organisation, structuring, storage, adaptation or alteration, retrieval, consultation, use, disclosure by transmission, dissemination or otherwise making available, alignment or combination, restriction, erasure or destruction;
- **text (IT, verbatim):**

  > 2) «trattamento» : qualsiasi operazione o insieme di operazioni, compiute con o senza l'ausilio di processi automatizzati e applicate a dati personali o insiemi di dati personali, come la raccolta, la registrazione, l'organizzazione, la strutturazione, la conservazione, l'adattamento o la modifica, l'estrazione, la consultazione, l'uso, la comunicazione mediante trasmissione, diffusione o qualsiasi altra forma di messa a disposizione, il raffronto o l'interconnessione, la limitazione, la cancellazione o la distruzione;
- **official_url:** act as adopted:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN and IT) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN and IT). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file of its language — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English and Italian, **consolidated** text (headers EN
  `04.05.2016 — 000.002`, IT `04.05.2016 — 000.003`), compared with the
  **original** OJ text: identical wording in both languages.
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** Pseudonymisation, defined separately, is `gdpr-art-4-5`.

### `gdpr-art-4-4`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 4, point (4), "profiling" / punto 4, «profilazione»
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > (4) ‘profiling’ means any form of automated processing of personal data consisting of the use of personal data to evaluate certain personal aspects relating to a natural person, in particular to analyse or predict aspects concerning that natural person's performance at work, economic situation, health, personal preferences, interests, reliability, behaviour, location or movements;
- **text (IT, verbatim):**

  > 4) «profilazione» : qualsiasi forma di trattamento automatizzato di dati personali consistente nell'utilizzo di tali dati personali per valutare determinati aspetti personali relativi a una persona fisica, in particolare per analizzare o prevedere aspetti riguardanti il rendimento professionale, la situazione economica, la salute, le preferenze personali, gli interessi, l'affidabilità, il comportamento, l'ubicazione o gli spostamenti di detta persona fisica;
- **official_url:** act as adopted, OJ L 119, 4.5.2016, p. 1:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN and IT) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN and IT). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file of its language — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English and Italian, **consolidated** text (headers EN
  `04.05.2016 — 000.002`, IT `04.05.2016 — 000.003`), compared with the
  **original** OJ text: identical wording in both languages (Italian layout
  differs: the original prints `4) «profilazione»:`, the consolidated file a
  bare `4)` label line).
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** The rule that uses this definition for decisions with legal or similarly significant effects is `gdpr-art-22`; the definition alone imposes no duty.

### `gdpr-art-4-5`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 4, point (5), "pseudonymisation" / punto 5,
  «pseudonimizzazione»
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > (5) ‘pseudonymisation’ means the processing of personal data in such a manner that the personal data can no longer be attributed to a specific data subject without the use of additional information, provided that such additional information is kept separately and is subject to technical and organisational measures to ensure that the personal data are not attributed to an identified or identifiable natural person;
- **text (IT, verbatim):**

  > 5) «pseudonimizzazione» : il trattamento dei dati personali in modo tale che i dati personali non possano più essere attribuiti a un interessato specifico senza l'utilizzo di informazioni aggiuntive, a condizione che tali informazioni aggiuntive siano conservate separatamente e soggette a misure tecniche e organizzative intese a garantire che tali dati personali non siano attribuiti a una persona fisica identificata o identificabile;
- **official_url:** act as adopted, OJ L 119, 4.5.2016, p. 1:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN and IT) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN and IT). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file of its language — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English and Italian, **consolidated** text (headers EN
  `04.05.2016 — 000.002`, IT `04.05.2016 — 000.003`), compared with the
  **original** OJ text: identical wording in both languages (Italian layout
  differs: the original prints the label inline, the consolidated file on its own line).
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** The definition states the conditions (additional information kept separately, under technical and organisational measures); it does not say that pseudonymised data stop being personal data. The recital on that point is `gdpr-recital-26`; the supervisory reading is `a29wp-wp216-pseudonymisation`. Whether data are personal for a recipient without the key is a separate question this entry does not answer. Pseudonymisation as a safeguard appears in `gdpr-art-89-1`.

### `gdpr-art-4-7`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 4(7) — "titolare del trattamento"
- **text_form:** normalized summary
- **text:** Defines the controller as the natural or legal person, authority,
  agency or other body which, alone or jointly with others, determines the
  purposes and means of the processing of personal data.
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** https://www.privacy-regulation.eu/it/4.htm — the official
  EUR-Lex endpoints were not retrievable by the available tooling (direct
  requests return HTTP 202 with `x-amzn-waf-action: challenge` and an empty
  body) — **verification_grade:** `mirror-corroborated`
- **language_version:** Italian, OJ text as republished by the mirror
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** Controller status is a **factual** question, not a labelling one —
  see `edpb-gl-07-2020`, which is the operative guidance for qualifying it.

### `gdpr-art-4-8`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 4(8) — "responsabile del trattamento"
- **text_form:** normalized summary
- **text:** Defines the processor as the person or body which processes personal
  data on behalf of the controller.
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** https://www.privacy-regulation.eu/it/4.htm — the official
  EUR-Lex endpoints were not retrievable by the available tooling (direct
  requests return HTTP 202 with `x-amzn-waf-action: challenge` and an empty
  body) — **verification_grade:** `mirror-corroborated`
- **language_version:** Italian, OJ text as republished by the mirror
- **verified:** 2026-07-31
- **legal_status:** `in force`

### `gdpr-art-4-11`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 4(11) — "consenso dell'interessato"
- **text_form:** normalized summary
- **text:** Consent must be a freely given, specific, informed and unambiguous
  indication of the data subject's wishes, expressed by a statement or by a
  clear affirmative action.
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** https://www.privacy-regulation.eu/it/4.htm — the official
  EUR-Lex endpoints were not retrievable by the available tooling (direct
  requests return HTTP 202 with `x-amzn-waf-action: challenge` and an empty
  body) — **verification_grade:** `mirror-corroborated`
- **language_version:** Italian, OJ text as republished by the mirror
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** Reach for consent only after checking that it is the *correct*
  basis — see `gdpr-art-6-1-b`.

### `gdpr-art-4-12`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 4, point (12), "personal data breach" / punto 12,
  «violazione dei dati personali»
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > (12) ‘personal data breach’ means a breach of security leading to the accidental or unlawful destruction, loss, alteration, unauthorised disclosure of, or access to, personal data transmitted, stored or otherwise processed;
- **text (IT, verbatim):**

  > 12) «violazione dei dati personali» : la violazione di sicurezza che comporta accidentalmente o in modo illecito la distruzione, la perdita, la modifica, la divulgazione non autorizzata o l'accesso ai dati personali trasmessi, conservati o comunque trattati;
- **official_url:** act as adopted:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN and IT) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN and IT). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file of its language — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English and Italian, **consolidated** text (headers EN
  `04.05.2016 — 000.002`, IT `04.05.2016 — 000.003`), compared with the
  **original** OJ text: identical wording in both languages.
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** The notification duties that use this definition are `gdpr-art-33-1`, `gdpr-art-33-3`, `gdpr-art-33-5` and `gdpr-art-34`.

### `gdpr-recital-26`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Recital 26 — identifiability; pseudonymised and anonymous
  information
- **text_form:** **verbatim**
- **text (EN):** "The principles of data protection should apply to any
  information concerning an identified or identifiable natural person. Personal
  data which have undergone pseudonymisation, which could be attributed to a
  natural person by the use of additional information should be considered to be
  information on an identifiable natural person. To determine whether a natural
  person is identifiable, account should be taken of all the means reasonably
  likely to be used, such as singling out, either by the controller or by another
  person to identify the natural person directly or indirectly. To ascertain
  whether means are reasonably likely to be used to identify the natural person,
  account should be taken of all objective factors, such as the costs of and the
  amount of time required for identification, taking into consideration the
  available technology at the time of the processing and technological
  developments. The principles of data protection should therefore not apply to
  anonymous information, namely information which does not relate to an
  identified or identifiable natural person or to personal data rendered
  anonymous in such a manner that the data subject is not or no longer
  identifiable. This Regulation does not therefore concern the processing of such
  anonymous information, including for statistical or research purposes."
- **official_url:** act as adopted, OJ L 119, 4.5.2016, p. 1 —
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679
- **consulted:** the act as adopted, retrieved on 2026-10-14 from the
  Publications Office's CELLAR resource endpoint
  (`https://publications.europa.eu/resource/celex/32016R0679`, the route recorded
  on `gdpr-art-87`), written to a file and read from it; the
  `eur-lex.europa.eu` render fetched the same day carries the same text —
  **verification_grade:** `primary-fetched`
- **language_version:** English, **original as adopted**. A consolidated text
  carries no recitals (the consolidated `02016R0679-20160504` has none), so the
  edition check runs through the corrigendum instead: it corrects recital 71 and
  no other recital (its full reach is listed in the Group A standing fields
  above). Recital 26 therefore reads as adopted.
- **verified:** 2026-10-14
- **legal_status:** `in force` (the recital of an act in force)
- **notes:** a recital gives the reasons for the act's provisions; cite it as
  the reading of the identifiability test, beside the defining articles, and
  never as an operative obligation on its own. The definitions it explains —
  Art. 4(1) (personal data) and Art. 4(5) (pseudonymisation) — are **not
  recorded** in this corpus. Two things the wording settles: pseudonymised data
  remain personal data, and the reasonableness test counts means used "by the
  controller or by another person". Whether a given dataset is anonymous is a
  question of fact for the controller, and nothing here decides it. The
  predecessor Directive's recital and the supervisory opinion that glosses it
  are in `a29wp-opinion-05-2014-anonymisation.md`.

## Principles

### `gdpr-art-5-1-a`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 5(1)(a) — lawfulness, fairness and transparency
- **text_form:** **verbatim**
- **text (EN):** "(a) processed lawfully, fairly and in a transparent manner in
  relation to the data subject ('lawfulness, fairness and transparency');"
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** The **transparency** limb is the general-principle anchor under the
  information-duty gap that `gdpr-art-13`/`gdpr-art-14` make concrete and
  enforceable. **Cite Art. 13/14 for the operative obligation; cite 5(1)(a) only
  for the underlying principle, never as a substitute for the specific duty.**

### `gdpr-art-5-1-b`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 5(1)(b) — purpose limitation
- **text_form:** **verbatim**
- **text (EN):** "(b) collected for specified, explicit and legitimate purposes
  and not further processed in a manner that is incompatible with those
  purposes; further processing for archiving purposes in the public interest,
  scientific or historical research purposes or statistical purposes shall, in
  accordance with Article 89(1), not be considered to be incompatible with the
  initial purposes ('purpose limitation');"
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`

### `gdpr-art-5-1-c`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 5(1)(c) — minimisation
- **text_form:** **verbatim**
- **text (EN):** "(c) adequate, relevant and limited to what is necessary in
  relation to the purposes for which they are processed ('data minimisation');"
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`

### `gdpr-art-5-1-d`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 5(1)(d) — accuracy
- **text_form:** **verbatim**
- **text (EN):** "(d) accurate and, where necessary, kept up to date; every
  reasonable step must be taken to ensure that personal data that are
  inaccurate, having regard to the purposes for which they are processed, are
  erased or rectified without delay ('accuracy');"
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`

### `gdpr-art-5-1-e`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 5(1)(e) — storage limitation
- **text_form:** **verbatim**
- **text (EN):** "(e) kept in a form which permits identification of data
  subjects for no longer than is necessary for the purposes for which the
  personal data are processed; personal data may be stored for longer periods
  insofar as the personal data will be processed solely for archiving purposes
  in the public interest, scientific or historical research purposes or
  statistical purposes in accordance with Article 89(1) subject to
  implementation of the appropriate technical and organisational measures
  required by this Regulation in order to safeguard the rights and freedoms of
  the data subject ('storage limitation');"
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`

### `gdpr-art-5-1-f`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 5(1)(f) — integrity and confidentiality
- **text_form:** **verbatim**
- **text (EN):** "(f) processed in a manner that ensures appropriate security of
  the personal data, including protection against unauthorised or unlawful
  processing and against accidental loss, destruction or damage, using
  appropriate technical or organisational measures ('integrity and
  confidentiality')."
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`

### `gdpr-art-5-2`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 5(2) — accountability
- **text_form:** **verbatim**
- **text (EN):** "2. The controller shall be responsible for, and be able to
  demonstrate compliance with, paragraph 1 ('accountability')."
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** `gdpr-art-24` is this principle **operationalised** as a concrete
  obligation. Cite 5(2) for the principle, 24 for the duty.

## Lawful basis

### `gdpr-art-6-1-a`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 6(1)(a) — consent as lawful basis
- **text_form:** **verbatim**
- **text (EN):** "(a) the data subject has given consent to the processing of
  his or her personal data for one or more specific purposes;"
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** Referenced from Art. 13(2)(c) / 14(2)(d) — a privacy notice cites
  this point **only if** consent is in fact the basis relied on for a given
  purpose. **Do not cite it by default.**

### `gdpr-art-6-1-b`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 6(1)(b) — contract necessity
- **text_form:** **verbatim**
- **text (EN):** "(b) processing is necessary for the performance of a contract
  to which the data subject is party or in order to take steps at the request of
  the data subject prior to entering into a contract;"
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** Carried forward as **assessment, not law**, standing on primary
  text: a service request raised by an existing counterparty under a live
  contract is normally grounded here rather than in consent. Qualification is a
  fact-specific determination for the controller.
  **It also gates `gdpr-art-20`** — see that entry.

### `gdpr-art-6-1-f`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 6(1)(f) — legitimate interests
- **text_form:** **verbatim**
- **text (EN):** "(f) processing is necessary for the purposes of the legitimate
  interests pursued by the controller or by a third party, except where such
  interests are overridden by the interests or fundamental rights and freedoms
  of the data subject which require protection of personal data, in particular
  where the data subject is a child." Followed by: "Point (f) of the first
  subparagraph shall not apply to processing carried out by public authorities
  in the performance of their tasks."
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` read-only proxy against
  the full EUR-Lex GDPR document, because EUR-Lex's direct endpoints return
  HTTP 202 with `x-amzn-waf-action: challenge` and an empty body —
  **verification_grade:** `proxy-sourced`
- **language_version:** English
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** This is the basis the LG München Google Fonts judgment turned on
  and **rejected on its facts**, because a non-infringing technical alternative
  existed so the disclosure was not "necessary" — see `../case-law/index.md` →
  `lg-muenchen-i-3-o-17493-20`.

### `gdpr-art-6-4`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 6(4) — compatibility of processing for a purpose other
  than that of collection / art. 6, paragrafo 4
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > 4. Where the processing for a purpose other than that for which the personal data have been collected is not based on the data subject's consent or on a Union or Member State law which constitutes a necessary and proportionate measure in a democratic society to safeguard the objectives referred to in Article 23(1), the controller shall, in order to ascertain whether processing for another purpose is compatible with the purpose for which the personal data are initially collected, take into account, inter alia:
  > (a) any link between the purposes for which the personal data have been collected and the purposes of the intended further processing;
  > (b) the context in which the personal data have been collected, in particular regarding the relationship between data subjects and the controller;
  > (c) the nature of the personal data, in particular whether special categories of personal data are processed, pursuant to Article 9, or whether personal data related to criminal convictions and offences are processed, pursuant to Article 10;
  > (d) the possible consequences of the intended further processing for data subjects;
  > (e) the existence of appropriate safeguards, which may include encryption or pseudonymisation.
- **text (IT, verbatim):**

  > 4. Laddove il trattamento per una finalità diversa da quella per la quale i dati personali sono stati raccolti non sia basato sul consenso dell'interessato o su un atto legislativo dell'Unione o degli Stati membri che costituisca una misura necessaria e proporzionata in una società democratica per la salvaguardia degli obiettivi di cui all'articolo 23, paragrafo 1, al fine di verificare se il trattamento per un'altra finalità sia compatibile con la finalità per la quale i dati personali sono stati inizialmente raccolti, il titolare del trattamento tiene conto, tra l'altro:
  > a) di ogni nesso tra le finalità per cui i dati personali sono stati raccolti e le finalità dell'ulteriore trattamento previsto;
  > b) del contesto in cui i dati personali sono stati raccolti, in particolare relativamente alla relazione tra l'interessato e il titolare del trattamento;
  > c) della natura dei dati personali, specialmente se siano trattate categorie particolari di dati personali ai sensi dell'articolo 9, oppure se siano trattati dati relativi a condanne penali e a reati ai sensi dell'articolo 10;
  > d) delle possibili conseguenze dell'ulteriore trattamento previsto per gli interessati;
  > e) dell'esistenza di garanzie adeguate, che possono comprendere la cifratura o la pseudonimizzazione.
- **official_url:** act as adopted:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN and IT) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN and IT). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file of its language — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English and Italian, **consolidated** text (headers EN
  `04.05.2016 — 000.002`, IT `04.05.2016 — 000.003`), compared with the
  **original** OJ text: identical wording in both languages.
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** Art. 23(1), which the paragraph cross-refers to, is `gdpr-art-23-1`. Purpose limitation itself is `gdpr-art-5-1-b`. A web-search summary attributed an Art. 6(4) holding to CJEU C-180/21; the judgment's operative part does not mention Art. 6(4) (see `cjeu-c-180-21`).

### `gdpr-art-7-1`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 7(1) — demonstrable consent
- **text_form:** normalized summary
- **text:** Where processing is based on consent, the controller must be able to
  demonstrate that the data subject has consented.
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** https://www.privacy-regulation.eu/it/7.htm — the official
  EUR-Lex endpoints were not retrievable by the available tooling (direct
  requests return HTTP 202 with `x-amzn-waf-action: challenge` and an empty
  body) — **verification_grade:** `mirror-corroborated`
- **language_version:** Italian, OJ text as republished by the mirror
- **verified:** 2026-07-31
- **legal_status:** `in force`

## Special categories of personal data

### `gdpr-art-9`

- **provision:** Article 9(1) and 9(2) — "Processing of special categories of
  personal data"
- **text_form:** **verbatim** (Group A; para. 1 in full, the complete ten-point
  derogation list of para. 2, plus paras. 3 and 4)
- **text (EN, para. 1):** "1. Processing of personal data revealing racial or
  ethnic origin, political opinions, religious or philosophical beliefs, or
  trade union membership, and the processing of genetic data, biometric data
  for the purpose of uniquely identifying a natural person, data concerning
  health or data concerning a natural person's sex life or sexual orientation
  shall be prohibited."
- **text (EN, para. 2 — the derogation list):** "2. Paragraph 1 shall not apply
  if one of the following applies: (a) the data subject has given explicit
  consent to the processing of those personal data for one or more specified
  purposes, except where Union or Member State law provide that the prohibition
  referred to in paragraph 1 may not be lifted by the data subject; (b)
  processing is necessary for the purposes of carrying out the obligations and
  exercising specific rights of the controller or of the data subject in the
  field of employment and social security and social protection law in so far
  as it is authorised by Union or Member State law or a collective agreement
  pursuant to Member State law providing for appropriate safeguards for the
  fundamental rights and the interests of the data subject; (c) processing is
  necessary to protect the vital interests of the data subject or of another
  natural person where the data subject is physically or legally incapable of
  giving consent; (d) processing is carried out in the course of its legitimate
  activities with appropriate safeguards by a foundation, association or any
  other not-for-profit body with a political, philosophical, religious or trade
  union aim and on condition that the processing relates solely to the members
  or to former members of the body or to persons who have regular contact with
  it in connection with its purposes and that the personal data are not
  disclosed outside that body without the consent of the data subjects; (e)
  processing relates to personal data which are manifestly made public by the
  data subject; (f) processing is necessary for the establishment, exercise or
  defence of legal claims or whenever courts are acting in their judicial
  capacity; (g) processing is necessary for reasons of substantial public
  interest, on the basis of Union or Member State law which shall be
  proportionate to the aim pursued, respect the essence of the right to data
  protection and provide for suitable and specific measures to safeguard the
  fundamental rights and the interests of the data subject; (h) processing is
  necessary for the purposes of preventive or occupational medicine, for the
  assessment of the working capacity of the employee, medical diagnosis, the
  provision of health or social care or treatment or the management of health
  or social care systems and services on the basis of Union or Member State law
  or pursuant to contract with a health professional and subject to the
  conditions and safeguards referred to in paragraph 3; (i) processing is
  necessary for reasons of public interest in the area of public health, such
  as protecting against serious cross-border threats to health or ensuring high
  standards of quality and safety of health care and of medicinal products or
  medical devices, on the basis of Union or Member State law which provides for
  suitable and specific measures to safeguard the rights and freedoms of the
  data subject, in particular professional secrecy; (j) processing is necessary
  for archiving purposes in the public interest, scientific or historical
  research purposes or statistical purposes in accordance with Article 89(1)
  based on Union or Member State law which shall be proportionate to the aim
  pursued, respect the essence of the right to data protection and provide for
  suitable and specific measures to safeguard the fundamental rights and the
  interests of the data subject."
- **text (EN, paras. 3 and 4):** "3. Personal data referred to in paragraph 1
  may be processed for the purposes referred to in point(h) of paragraph 2 when
  those data are processed by or under the responsibility of a professional
  subject to the obligation of professional secrecy under Union or Member State
  law or rules established by national competent bodies or by another person
  also subject to an obligation of secrecy under Union or Member State law or
  rules established by national competent bodies. 4. Member States may maintain
  or introduce further conditions, including limitations, with regard to the
  processing of genetic data, biometric data or data concerning health."
- **verified:** 2026-08-05 — transcribed from a retained 2026-08-05 EUR-Lex EN
  snapshot, same pass and route as the Art. 28(3) entries, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** The **prohibition-plus-derogation structure**: para. 1 bans
  processing of the special categories outright; para. 2 is the **exhaustive
  list of ten bases** on which the prohibition is lifted; paras. 3 and 4 add
  the professional-secrecy conditions for point (h) and a Member-State
  competence to add conditions. Two cross-links that matter for this corpus:
  point (b) is the **employment-law** basis — the counterpart of the Italian
  surveillance regime in `../national/it-workers-statute.md` (Art. 4
  L. 300/1970), which
  conditions worker-data controls on collective agreement or Ispettorato
  authorisation; and **point (a)** (explicit consent) is one of the two
  basis-gates of `gdpr-art-20` (portability). **Proxy artifact flagged,
  transcribed as fetched:** para. 3 renders "point(h)" without a space; the
  published OJ text reads "point (h)". **`gdpr-art-30-5` (the 250-employee
  carve-out) is defeated by processing of special categories** — read the two
  entries together.

## Information duties and data-subject rights

Arts. 11 and 12 come first because they govern how every right below is
answered: Art. 11 settles what happens when the controller cannot identify the
person asking, and Art. 12 sets the form, the fee rule and the clock for every
answer under Arts. 13 to 22 and 34.

### `gdpr-art-11`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 11, "Processing which does not require
  identification", paras. 1 and 2 (the whole article)
- **text_form:** **verbatim**
- **text (EN):** "1. If the purposes for which a controller processes personal
  data do not or do no longer require the identification of a data subject by
  the controller, the controller shall not be obliged to maintain, acquire or
  process additional information in order to identify the data subject for the
  sole purpose of complying with this Regulation. 2. Where, in cases referred to
  in paragraph 1 of this Article, the controller is able to demonstrate that it
  is not in a position to identify the data subject, the controller shall inform
  the data subject accordingly, if possible. In such cases, Articles 15 to 20
  shall not apply except where the data subject, for the purpose of exercising
  his or her rights under those articles, provides additional information
  enabling his or her identification."
- **official_url:** act as adopted —
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated text —
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** both editions retrieved on 2026-10-14 from the Publications
  Office's CELLAR resource endpoint (the route recorded on `gdpr-art-87`), each
  written to a file and read from it; the `eur-lex.europa.eu` render fetched the
  same day carries the same text — **verification_grade:** `primary-fetched`
- **language_version:** English. **Both editions read and compared** — the act
  as adopted, CELEX `32016R0679`, and the **consolidated** text, CELEX
  `02016R0679-20160504`, as at 4 May 2016. The article reads the same in the
  two, and the corrigendum does not reach it (Group A standing fields above).
- **verified:** 2026-10-14
- **legal_status:** `in force`
- **notes:** the exemption in para. 2 runs from Arts. 15 to 20 only, so
  Art. 21 (objection) and Art. 22 are outside it; para. 1 relieves only the duty
  to keep or obtain identifying information "for the sole purpose of complying
  with this Regulation". The burden
  sits with the controller, which must be "able to demonstrate" that it cannot
  identify the person, and the data subject can lift the exemption by supplying
  identifying information. `gdpr-art-12` para. 2 is the other half: in an
  Art. 11(2) case the controller still may not refuse to act unless it makes
  that demonstration. Whether a given controller can identify a given person is
  a fact about a system, not about this article.

### `gdpr-art-12`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 12, "Transparent information, communication and
  modalities for the exercise of the rights of the data subject", paras. 1–8
  (the whole article)
- **text_form:** **verbatim**
- **text (EN, paras. 1–4):** "1. The controller shall take appropriate measures
  to provide any information referred to in Articles 13 and 14 and any
  communication under Articles 15 to 22 and 34 relating to processing to the
  data subject in a concise, transparent, intelligible and easily accessible
  form, using clear and plain language, in particular for any information
  addressed specifically to a child. The information shall be provided in
  writing, or by other means, including, where appropriate, by electronic
  means. When requested by the data subject, the information may be provided
  orally, provided that the identity of the data subject is proven by other
  means. 2. The controller shall facilitate the exercise of data subject rights
  under Articles 15 to 22. In the cases referred to in Article 11(2), the
  controller shall not refuse to act on the request of the data subject for
  exercising his or her rights under Articles 15 to 22, unless the controller
  demonstrates that it is not in a position to identify the data subject. 3. The
  controller shall provide information on action taken on a request under
  Articles 15 to 22 to the data subject without undue delay and in any event
  within one month of receipt of the request. That period may be extended by two
  further months where necessary, taking into account the complexity and number
  of the requests. The controller shall inform the data subject of any such
  extension within one month of receipt of the request, together with the
  reasons for the delay. Where the data subject makes the request by electronic
  form means, the information shall be provided by electronic means where
  possible, unless otherwise requested by the data subject. 4. If the controller
  does not take action on the request of the data subject, the controller shall
  inform the data subject without delay and at the latest within one month of
  receipt of the request of the reasons for not taking action and on the
  possibility of lodging a complaint with a supervisory authority and seeking a
  judicial remedy."
- **text (EN, paras. 5–8):** "5. Information provided under Articles 13 and 14
  and any communication and any actions taken under Articles 15 to 22 and 34
  shall be provided free of charge. Where requests from a data subject are
  manifestly unfounded or excessive, in particular because of their repetitive
  character, the controller may either: (a) charge a reasonable fee taking into
  account the administrative costs of providing the information or
  communication or taking the action requested; or (b) refuse to act on the
  request. The controller shall bear the burden of demonstrating the manifestly
  unfounded or excessive character of the request. 6. Without prejudice to
  Article 11, where the controller has reasonable doubts concerning the identity
  of the natural person making the request referred to in Articles 15 to 21, the
  controller may request the provision of additional information necessary to
  confirm the identity of the data subject. 7. The information to be provided to
  data subjects pursuant to Articles 13 and 14 may be provided in combination
  with standardised icons in order to give in an easily visible, intelligible
  and clearly legible manner a meaningful overview of the intended processing.
  Where the icons are presented electronically they shall be machine-readable.
  8. The Commission shall be empowered to adopt delegated acts in accordance
  with Article 92 for the purpose of determining the information to be
  presented by the icons and the procedures for providing standardised icons."
- **official_url:** act as adopted —
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated text —
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** both editions retrieved on 2026-10-14 from the Publications
  Office's CELLAR resource endpoint (the route recorded on `gdpr-art-87`), each
  written to a file and read from it; the `eur-lex.europa.eu` render fetched the
  same day carries the same text — **verification_grade:** `primary-fetched`
- **language_version:** English. **Both editions read and compared** — CELEX
  `32016R0679` as adopted and the **consolidated** CELEX `02016R0679-20160504`,
  as at 4 May 2016. The article reads the same in the two, and the corrigendum
  does not reach it (Group A standing fields above).
- **verified:** 2026-10-14
- **legal_status:** `in force`
- **notes:** **The periods in para. 3 are the numbers on this page most often
  cited, and they are formulas, not dates:** one month from receipt of the
  request, extendable "by two further months" where necessary for complexity and
  number, with notice of the extension and its reasons due inside the first
  month. Both figures are `primary-fetched` here. Para. 4's one month for
  explaining a refusal runs from the same receipt. The phrase "by electronic
  form means" in para. 3 is the published wording, transcribed as fetched. Para. 5's fee and
  refusal options are exceptions whose burden sits on the controller. Para. 6
  lets the controller ask for identifying information only on reasonable doubt,
  and only for requests under Arts. 15 to 21; read it with `gdpr-art-11`.

### `gdpr-art-13`

- **instrument:** Regulation (EU) 2016/679 (General Data Protection Regulation)
- **provision:** Article 13 — "Information to be provided where personal data are
  collected from the data subject" / "Informazioni da fornire qualora i dati
  personali siano raccolti presso l'interessato"
- **text_form:** **per span, not uniform** — `verbatim` only for the
  para. 4 sentence quoted below; the paras. 1–3 structure is a
  `normalized summary` restatement — **not the article's words; do not
  quote it** (the full text was consulted in EN and IT)
- **text (EN, the operative structure):** para. 1 requires, **at the time the
  data are obtained**, (a) controller identity and contact details; (b) DPO
  contact details where applicable; (c) purposes **and the legal basis**;
  (d) the legitimate interests where the basis is Art. 6(1)(f); (e) recipients or
  categories of recipient; (f) third-country transfer intentions, the existence
  or absence of an adequacy decision, and the safeguards relied on. Para. 2 adds
  (a) storage period or the criteria for it; (b) the rights of access,
  rectification, erasure, restriction, objection **and portability**; (c) the
  right to withdraw consent where consent is the basis; (d) the right to lodge a
  complaint with a supervisory authority; (e) whether providing the data is a
  statutory or contractual requirement and the consequences of not providing it;
  (f) the existence of automated decision-making. Para. 3 covers further
  processing for a new purpose. **Para. 4: "Paragraphs 1, 2 and 3 shall not apply
  where and insofar as the data subject already has the information."**
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` proxy against the full
  EUR-Lex GDPR document — **verification_grade:** `proxy-sourced`
- **language_version:** English **and Italian**, both consulted in full
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** **This is an information duty, not a consent duty**, and that
  distinction is the point of the entry. A controller can hold a perfectly valid
  Art. 6(1)(b) contract-necessity basis and still breach Art. 13 if no notice
  exists. The absence of a privacy notice is a gap **against Art. 13** (and
  Art. 14 for data not collected directly), **independent** of whatever the
  correct lawful basis turns out to be.

### `gdpr-art-14`

- **instrument:** Regulation (EU) 2016/679 (General Data Protection Regulation)
- **provision:** Article 14 — information duty where personal data have **not**
  been obtained from the data subject
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (EN and IT, all five paragraphs)
- **text (EN, the differences that matter):** para. 1 mirrors Art. 13(1) but adds
  **(d) the categories of personal data concerned**; para. 2 adds **(f) the
  source of the data, and whether it came from publicly accessible sources**.
  Para. 3 sets the timing: within a reasonable period and **at the latest within
  one month**, or at first communication with the data subject, or at first
  disclosure to another recipient — whichever comes first. Para. 5 carries four
  exemptions: the data subject already has the information; provision is
  impossible or a disproportionate effort; obtaining or disclosure is expressly
  laid down by law; or the data are subject to professional secrecy.
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` proxy against the full
  EUR-Lex GDPR document — **verification_grade:** `proxy-sourced`
- **language_version:** English **and Italian**, both verbatim
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** Engages whenever a controller holds personal data it did not collect
  from the data subject — e.g. contact details supplied by a business customer
  about its own employees, who then interact with the controller directly.
  Whether that fact pattern arises in a given deployment is a fact question about
  the data actually held, not something this entry decides.

### `gdpr-art-14-5`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 14(5)(a)–(d) — the cases in which paras. 1–4 of
  Art. 14 do not apply / art. 14, paragrafo 5
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > 5. Paragraphs 1 to 4 shall not apply where and insofar as:
  > (a) the data subject already has the information;
  > (b) the provision of such information proves impossible or would involve a disproportionate effort, in particular for processing for archiving purposes in the public interest, scientific or historical research purposes or statistical purposes, subject to the conditions and safeguards referred to in Article 89(1) or in so far as the obligation referred to in paragraph 1 of this Article is likely to render impossible or seriously impair the achievement of the objectives of that processing. In such cases the controller shall take appropriate measures to protect the data subject's rights and freedoms and legitimate interests, including making the information publicly available;
  > (c) obtaining or disclosure is expressly laid down by Union or Member State law to which the controller is subject and which provides appropriate measures to protect the data subject's legitimate interests; or
  > (d) where the personal data must remain confidential subject to an obligation of professional secrecy regulated by Union or Member State law, including a statutory obligation of secrecy.
- **text (IT, verbatim):**

  > 5. I paragrafi da 1 a 4 non si applicano se e nella misura in cui:
  > a) l'interessato dispone già delle informazioni;
  > b) comunicare tali informazioni risulta impossibile o implicherebbe uno sforzo sproporzionato; in particolare per il trattamento a fini di archiviazione nel pubblico interesse, di ricerca scientifica o storica o a fini statistici, fatte salve le condizioni e le garanzie di cui all'articolo 89, paragrafo 1, o nella misura in cui l'obbligo di cui al paragrafo 1 del presente articolo rischi di rendere impossibile o di pregiudicare gravemente il conseguimento delle finalità di tale trattamento. In tali casi, il titolare del trattamento adotta misure appropriate per tutelare i diritti, le libertà e i legittimi interessi dell'interessato, anche rendendo pubbliche le informazioni;
  > c) l'ottenimento o la comunicazione sono espressamente previsti dal diritto dell'Unione o dello Stato membro cui è soggetto il titolare del trattamento e che prevede misure appropriate per tutelare gli interessi legittimi dell'interessato; oppure
  > d) qualora i dati personali debbano rimanere riservati conformemente a un obbligo di segreto professionale disciplinato dal diritto dell'Unione o degli Stati membri, compreso un obbligo di segretezza previsto per legge.
- **official_url:** act as adopted:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN and IT) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN and IT). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file of its language — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English and Italian, **consolidated** text (headers EN
  `04.05.2016 — 000.002`, IT `04.05.2016 — 000.003`), compared with the
  **original** OJ text: identical wording in both languages.
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** Paragraph 5 has its own home here, at its own grade, separate from the rest of Art. 14 (`gdpr-art-14`). Art. 89(1), cross-referred to in point (b), is `gdpr-art-89-1`. The one supervisory text in the corpus that reads point (b) is a consultation draft on web scraping for generative AI, `edpb-gl-03-2026-para-25` to `-para-30` (`edpb-guidelines-03-2026.md`): guidance, not law, and not final.

### `gdpr-art-15`

- **instrument:** Regulation (EU) 2016/679 (General Data Protection Regulation)
- **provision:** Article 15 — "Right of access by the data subject" / "Diritto di
  accesso dell'interessato"
- **text_form:** **per span, not uniform** — `verbatim` only for the
  spans in quotation marks below; the surrounding structure is a
  `normalized summary` restatement — **not the article's words; do not
  quote it** (the full text was consulted in EN and IT)
- **text (EN, para. 1):** the data subject has the right to obtain **confirmation
  as to whether or not** personal data concerning them are being processed and,
  where so, **access to the data** plus eight items: (a) purposes; (b) categories
  of data; (c) recipients or categories of recipient, in particular in third
  countries; (d) the envisaged storage period, or the criteria for it; (e) the
  existence of the rights to rectification, erasure, restriction and objection;
  (f) the right to lodge a complaint; (g) where the data were not collected from
  the data subject, any available information as to their source; (h) the
  existence of automated decision-making including profiling, with meaningful
  information about the logic involved.
- **text (EN, para. 3 — the format constraint):** "The controller shall provide a
  copy of the personal data undergoing processing… Where the data subject makes
  the request by electronic means, and unless otherwise requested by the data
  subject, the information shall be provided in **a commonly used electronic
  form**." Para. 4: the right to a copy "shall not adversely affect the rights and
  freedoms of others."
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` proxy against the full
  EUR-Lex GDPR document — **verification_grade:** `proxy-sourced`
- **language_version:** English **and Italian**, both verbatim
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** **A manual procedure can satisfy Art. 15 in principle** — the GDPR
  mandates no self-service portal and no automation — **provided** it reliably
  produces all eight content elements and, for an electronic request, delivers a
  copy in a "commonly used electronic form" within the Art. 12(3) time limit
  (`gdpr-art-12`).

### `gdpr-art-20`

- **instrument:** Regulation (EU) 2016/679 (General Data Protection Regulation)
- **provision:** Article 20 — "Right to data portability" / "Diritto alla
  portabilità dei dati"
- **text_form:** **verbatim** (EN and IT, all four paragraphs)
- **text (EN, para. 1 — read the gate carefully):** the data subject has the
  right to receive the personal data **which he or she has provided to a
  controller**, "in a structured, commonly used and machine-readable format",
  and to transmit them to another controller without hindrance, **where:**
  "(a) the processing is based on consent pursuant to point (a) of Article 6(1)
  or point (a) of Article 9(2) **or on a contract pursuant to point (b) of
  Article 6(1)**; **and** (b) the processing is carried out by **automated
  means**." Para. 2 adds direct controller-to-controller transmission "where
  technically feasible". Para. 3: the right "shall be without prejudice to
  Article 17" and does not apply to public-interest/official-authority
  processing. Para. 4: it must not adversely affect the rights and freedoms of
  others.
- **official_url:**
  https://eur-lex.europa.eu/legal-content/IT/TXT/?uri=CELEX:32016R0679 ·
  official Italian OJ PDF: https://eur-lex.europa.eu/eli/reg/2016/679/oj/ita/pdf
- **consulted:** direct `curl` through the `r.jina.ai` proxy against the full
  EUR-Lex GDPR document — **verification_grade:** `proxy-sourced`
- **language_version:** English **and Italian**, both verbatim
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes — THE ASYMMETRY, and any framing that collapses it is wrong.**
  **Art. 20 is basis-gated; Art. 15 is not.** Three concrete differences:
  1. **Art. 15 applies regardless of lawful basis. Art. 20 applies only where
     the basis is consent or contract, *and* processing is automated.**
  2. **The output standard is stricter.** Art. 20 requires "structured, commonly
     used **and machine-readable**"; Art. 15(3) requires only "a commonly used
     electronic form". A PDF or a printed pack can satisfy Art. 15 and fail
     Art. 20.
  3. **The scope is narrower.** Art. 20 reaches only data the data subject
     *provided*; Art. 15 reaches all personal data being processed.

   **"One manual procedure satisfies both rights identically" is wrong on the
   statute.** It may satisfy Art. 15 while failing Art. 20's format requirement,
   and it may be unnecessary for Art. 20 entirely if no consent/contract basis
   applies. What the two rights share is the clock: a request under either is
   answered within the Art. 12(3) period (`gdpr-art-12`).

### `gdpr-art-16`

- **provision:** Article 16 — "Right to rectification"
- **text_form:** **verbatim**
- **text (EN):** "The data subject shall have the right to obtain from the
  controller without undue delay the rectification of inaccurate personal data
  concerning him or her. Taking into account the purposes of the processing, the
  data subject shall have the right to have incomplete personal data completed,
  including by means of providing a supplementary statement."
- **verified:** 2026-08-05 — transcribed from the retained 2026-08-05 EUR-Lex EN
  snapshot, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** Two limbs: **rectification** of inaccurate data and **completion**
  of incomplete data. It is the right `gdpr-art-13`/`gdpr-art-14` notices must
  mention (Art. 13(2)(b)) and `gdpr-art-15` access replies must flag under
  Art. 15(1)(e); its exercise triggers the `gdpr-art-19` notification duty.

### `gdpr-art-18`

- **provision:** Article 18 — "Right to restriction of processing"
- **text_form:** **verbatim** (all three paragraphs)
- **text (EN):** "1. The data subject shall have the right to obtain from the
  controller restriction of processing where one of the following applies:
  (a) the accuracy of the personal data is contested by the data subject, for a
  period enabling the controller to verify the accuracy of the personal data;
  (b) the processing is unlawful and the data subject opposes the erasure of the
  personal data and requests the restriction of their use instead; (c) the
  controller no longer needs the personal data for the purposes of the
  processing, but they are required by the data subject for the establishment,
  exercise or defence of legal claims; (d) the data subject has objected to
  processing pursuant to Article 21(1) pending the verification whether the
  legitimate grounds of the controller override those of the data subject.
  2. Where processing has been restricted under paragraph 1, such personal data
  shall, with the exception of storage, only be processed with the data
  subject's consent or for the establishment, exercise or defence of legal
  claims or for the protection of the rights of another natural or legal person
  or for reasons of important public interest of the Union or of a Member State.
  3. A data subject who has obtained restriction of processing pursuant to
  paragraph 1 shall be informed by the controller before the restriction of
  processing is lifted."
- **verified:** 2026-08-05 — transcribed from the retained 2026-08-05 EUR-Lex EN
  snapshot, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** A **middle state between full processing and erasure**: the data
  are kept (storage is always allowed) but their further processing is limited
  to the listed grounds. Point (d) makes restriction the **automatic pendant of
  an Art. 21 objection** while the balancing test is pending — read with
  `gdpr-art-21`, Art. 21(1). Lifting the restriction requires **prior notice
  to the data subject** (para. 3). Triggers the `gdpr-art-19` notification duty.

### `gdpr-art-19`

- **provision:** Article 19 — "Notification obligation regarding rectification
  or erasure of personal data or restriction of processing"
- **text_form:** **verbatim**
- **text (EN):** "The controller shall communicate any rectification or erasure
  of personal data or restriction of processing carried out in accordance with
  Article 16, Article 17(1) and Article 18 to each recipient to whom the
  personal data have been disclosed, unless this proves impossible or involves
  disproportionate effort. The controller shall inform the data subject about
  those recipients if the data subject requests it."
- **verified:** 2026-08-05 — transcribed from the retained 2026-08-05 EUR-Lex EN
  snapshot, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** **The cascade duty**: every rectification, erasure or restriction
  under Arts. 16, 17(1) and 18 must be communicated to **each recipient** the
  data were disclosed to — with a **disproportionate-effort exception** — and
  the data subject may ask **who** was told.

### `gdpr-art-21`

- **provision:** Article 21 — "Right to object" (all six paragraphs)
- **text_form:** **verbatim**
- **text (EN):** "1. The data subject shall have the right to object, on grounds
  relating to his or her particular situation, at any time to processing of
  personal data concerning him or her which is based on point (e) or (f) of
  Article 6(1), including profiling based on those provisions. The controller
  shall no longer process the personal data unless the controller demonstrates
  compelling legitimate grounds for the processing which override the
  interests, rights and freedoms of the data subject or for the establishment,
  exercise or defence of legal claims. 2. Where personal data are processed for
  direct marketing purposes, the data subject shall have the right to object at
  any time to processing of personal data concerning him or her for such
  marketing, which includes profiling to the extent that it is related to such
  direct marketing. 3. Where the data subject objects to processing for direct
  marketing purposes, the personal data shall no longer be processed for such
  purposes. 4. At the latest at the time of the first communication with the
  data subject, the right referred to in paragraphs 1 and 2 shall be explicitly
  brought to the attention of the data subject and shall be presented clearly
  and separately from any other information. 5. In the context of the use of
  information society services, and notwithstanding Directive 2002/58/EC, the
  data subject may exercise his or her right to object by automated means using
  technical specifications. 6. Where personal data are processed for scientific
  or historical research purposes or statistical purposes pursuant to Article
  89(1), the data subject, on grounds relating to his or her particular
  situation, shall have the right to object to processing of personal data
  concerning him or her, unless the processing is necessary for the performance
  of a task carried out for reasons of public interest."
- **verified:** 2026-08-05 — transcribed from the retained 2026-08-05 EUR-Lex EN
  snapshot, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** **The counterweight to `gdpr-art-6-1-f`** (legitimate interests):
  objection under para. 1 shifts the burden to the controller to demonstrate
  **compelling** legitimate grounds. Para. 2's direct-marketing objection is
  **absolute and basis-independent** (paras. 2 and 3), and para. 4 imposes a
  **standalone transparency duty** — the objection right must be brought to the
  data subject's attention "clearly and separately from any other information"
  at first communication, i.e. alongside the Art. 13/14 notice. An objection
  under para. 1 is one of the six erasure grounds of `gdpr-art-17-1`, point
  (c), and triggers restriction under `gdpr-art-18` (point (d) of its
  para. 1).

### `gdpr-art-22`

- **provision:** Article 22 — "Automated individual decision-making, including
  profiling" (all four paragraphs)
- **text_form:** **verbatim**
- **text (EN):** "1. The data subject shall have the right not to be subject to
  a decision based solely on automated processing, including profiling, which
  produces legal effects concerning him or her or similarly significantly
  affects him or her. 2. Paragraph 1 shall not apply if the decision: (a) is
  necessary for entering into, or performance of, a contract between the data
  subject and a data controller; (b) is authorised by Union or Member State law
  to which the controller is subject and which also lays down suitable measures
  to safeguard the data subject's rights and freedoms and legitimate interests;
  or (c) is based on the data subject's explicit consent. 3. In the cases
  referred to in points (a) and (c) of paragraph 2, the data controller shall
  implement suitable measures to safeguard the data subject's rights and
  freedoms and legitimate interests, at least the right to obtain human
  intervention on the part of the controller, to express his or her point of
  view and to contest the decision. 4. Decisions referred to in paragraph 2
  shall not be based on special categories of personal data referred to in
  Article 9(1), unless point (a) or (g) of Article 9(2) applies and suitable
  measures to safeguard the data subject's rights and freedoms and legitimate
  interests are in place."
- **verified:** 2026-08-05 — transcribed from the retained 2026-08-05 EUR-Lex EN
  snapshot, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** Three gates to read precisely: **"based solely on automated
  processing"** (a human that meaningfully intervenes takes the decision out of
  the article), **"legal effects … or similarly significantly affects"** (the
  materiality threshold), and the **para. 2 exceptions** (contract necessity,
  authorised by law, explicit consent) — which, when used, trigger the para. 3
  safeguards (human intervention, expressing one's point of view, contesting
  the decision). Para. 4 **re-bans special-category bases** for such decisions
  except under Art. 9(2)(a)/(g) with safeguards. The article is **referenced by
  `gdpr-art-47`, Art. 47(2)(e)** (BCR content) and by the Art. 13(2)(f)/15(1)(h)
  information duties. **Extraction note:** the retained snapshot's rendering
  runs the following section header ("Section 5 — Restrictions") into the
  article's tail; that header is **not** part of Art. 22 and is excluded above.

### `gdpr-art-24`

- **provision:** Article 24 — "Responsibility of the controller"
- **text_form:** **verbatim**
- **text (EN):** "1. Taking into account the nature, scope, context and purposes
  of processing as well as the risks of varying likelihood and severity for the
  rights and freedoms of natural persons, the controller shall implement
  appropriate technical and organisational measures to ensure and **to be able to
  demonstrate** that processing is performed in accordance with this Regulation.
  Those measures shall be reviewed and updated where necessary. 2. Where
  proportionate in relation to processing activities, the measures referred to in
  paragraph 1 shall include the implementation of appropriate data protection
  policies by the controller. 3. Adherence to approved codes of conduct as
  referred to in Article 40 or approved certification mechanisms as referred to
  in Article 42 may be used as an element by which to demonstrate compliance with
  the obligations of the controller."
- **notes:** **The accountability principle operationalised.** Art. 5(2) states
  the principle; Art. 24 states the concrete duty to implement and evidence
  measures scaled to risk; Arts. 25, 28, 30, 32 and 35 each particularise it for
  one mechanism. **Cite Art. 24 when the point is the general duty to have and
  evidence a compliance programme**, not any single mechanism.

## Erasure

### `gdpr-art-17-1`

- **provision:** Article 17(1) — right to erasure ("right to be forgotten")
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (all **six** grounds, (a)–(f))
- **text:** The data subject has the right to obtain erasure without undue delay
  where one of six grounds applies: (a) the data are no longer necessary for the
  purposes; (b) consent is withdrawn and there is no other basis; (c) the data
  subject objects under Art. 21 and there are no overriding legitimate grounds;
  (d) the data have been unlawfully processed; (e) erasure is required by a legal
  obligation; **(f) the data were collected in relation to the offer of
  information society services referred to in Article 8(1)**.
- **notes:** Art. 17(1) has **six** grounds, (a)–(f), not four. Ground (f) —
  data collected in relation to the offer of information society services under
  Art. 8(1) — is easy to omit, and any "the grounds are…" statement that lists
  fewer than six is incomplete. Verify against this entry, not against memory
  of it.

### `gdpr-art-17-3-b`

- **provision:** Article 17(3)(b) — exemption
- **text_form:** normalized summary
- **text:** The right to erasure does not apply to the extent that processing is
  necessary for compliance with a legal obligation which requires processing
  under Union or Member State law, or for the performance of a task carried out
  in the public interest or in the exercise of official authority.
- **consulted:** https://www.privacy-regulation.eu/it/17.htm —
  **verification_grade:** `mirror-corroborated`. **Deliberately NOT upgraded.**
  The 2026-07-31 pass fetched Art. 17 and transcribed **paragraph 1 only**;
  paragraph 3(b) is present in the retained snapshot but was **not transcribed**,
  so this entry keeps its weaker grade rather than inheriting its neighbour's.
  Upgrading it on the strength of "the article was fetched" would be exactly the
  page-level averaging `../_schema.md` rule 4 forbids.
- **language_version:** Italian, OJ text as republished by the mirror (this
  entry does **not** inherit Group A's English standing value).
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** **An easily over-claimed entry.** It exempts **only what the legal
  obligation actually requires** — where the obligation is an Italian
  accounting/tax retention duty, that is `it-cc-art-2220`,
  `it-dpr-633-1972-art-39` and `it-dpr-600-1973-art-22`, and their scope is the
  accounting/tax record, not everything attached to a transaction. Retaining
  more than those provisions require is not covered by this exemption. Scope
  qualification is a fact-specific determination for the controller.

### `gdpr-art-23-1`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 23, "Restrictions" / "Limitazioni", paragraph 1,
  points (a)–(j). Paragraphs 2 and 3 are `not recorded` here (not transcribed).
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > 1. Union or Member State law to which the data controller or processor is subject may restrict by way of a legislative measure the scope of the obligations and rights provided for in Articles 12 to 22 and Article 34, as well as Article 5 in so far as its provisions correspond to the rights and obligations provided for in Articles 12 to 22, when such a restriction respects the essence of the fundamental rights and freedoms and is a necessary and proportionate measure in a democratic society to safeguard:
  > (a) national security;
  > (b) defence;
  > (c) public security;
  > (d) the prevention, investigation, detection or prosecution of criminal offences or the execution of criminal penalties, including the safeguarding against and the prevention of threats to public security;
  > (e) other important objectives of general public interest of the Union or of a Member State, in particular an important economic or financial interest of the Union or of a Member State, including monetary, budgetary and taxation a matters, public health and social security;
  > (f) the protection of judicial independence and judicial proceedings;
  > (g) the prevention, investigation, detection and prosecution of breaches of ethics for regulated professions;
  > (h) a monitoring, inspection or regulatory function connected, even occasionally, to the exercise of official authority in the cases referred to in points (a) to (e) and (g);
  > (i) the protection of the data subject or the rights and freedoms of others;
  > (j) the enforcement of civil law claims.
- **text (IT, verbatim):**

  > 1. Il diritto dell'Unione o dello Stato membro cui è soggetto il titolare del trattamento o il responsabile del trattamento può limitare, mediante misure legislative, la portata degli obblighi e dei diritti di cui agli articoli da 12 a 22 e 34, nonché all'articolo 5, nella misura in cui le disposizioni ivi contenute corrispondano ai diritti e agli obblighi di cui agli articoli da 12 a 22, qualora tale limitazione rispetti l'essenza dei diritti e delle libertà fondamentali e sia una misura necessaria e proporzionata in una società democratica per salvaguardare:
  > a) la sicurezza nazionale;
  > b) la difesa;
  > c) la sicurezza pubblica;
  > d) la prevenzione, l'indagine, l'accertamento e il perseguimento di reati o l'esecuzione di sanzioni penali, incluse la salvaguardia contro e la prevenzione di minacce alla sicurezza pubblica;
  > e) altri importanti obiettivi di interesse pubblico generale dell'Unione o di uno Stato membro, in particolare un rilevante interesse economico o finanziario dell'Unione o di uno Stato membro, anche in materia monetaria, di bilancio e tributaria, di sanità pubblica e sicurezza sociale;
  > f) la salvaguardia dell'indipendenza della magistratura e dei procedimenti giudiziari;
  > g) le attività volte a prevenire, indagare, accertare e perseguire violazioni della deontologia delle professioni regolamentate;
  > h) una funzione di controllo, d'ispezione o di regolamentazione connessa, anche occasionalmente, all'esercizio di pubblici poteri nei casi di cui alle lettere da a), a e) e g);
  > i) la tutela dell'interessato o dei diritti e delle libertà altrui;
  > j) l'esecuzione delle azioni civili.
- **official_url:** act as adopted, OJ L 119, 4.5.2016, p. 1:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN and IT) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN and IT). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file of its language — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English and Italian, **consolidated** text (headers EN
  `04.05.2016 — 000.002`, IT `04.05.2016 — 000.003`), compared with the
  **original** OJ text: the whole article reads the same in both editions of
  each language.
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** **"taxation a matters" in point (e) is the English text as both snapshots print it**; it is not a transcription slip, and a quotation should keep it. The clause grounds no restriction on its own: what limits a right is the Union or national legislative measure, which must be found and cited separately. Paragraphs 2 and 3 are `not recorded` here. A CJEU lead on points (f) and (j), C-268/21 (*Norra Stockholm Bygg*, 2 March 2023), is known only from its title descriptor and has **no entry** (lead, not fetched).

---

## By design and by default

### `gdpr-art-25-1`

- **provision:** Article 25(1) — data protection by design
- **text_form:** **normalized summary** — a faithful restatement, **not the
  law's words; do not quote it**. (Group A provenance; the fetched OJ wording
  was confirmed to match this summary closely, but the wording itself was not
  transcribed here.)
- **text:** The controller must implement appropriate technical and
  organisational measures (pseudonymisation is the named example) designed to
  implement the data-protection principles effectively, both when determining
  the means of processing and at the time of the processing itself.

### `gdpr-art-25-2`

- **provision:** Article 25(2) — data protection by default
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (Group A)
- **text:** By default, only personal data necessary for each specific purpose
  may be processed — as to the amount collected, the extent of processing, the
  storage period and accessibility — and in particular personal data must not by
  default be made accessible, without the individual's intervention, to an
  indefinite number of natural persons.

## Processors

**Art. 28 was fetched in full (all ten paragraphs) on 2026-07-31, and the full
text was re-fetched 2026-08-05 after the 2026-07-31 snapshot was cleared.** All
eight sub-paragraphs of paragraph 3 — (a) through (h) — are recorded as their
own entries below.

### `gdpr-art-28-1`

- **provision:** Article 28(1)
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (Group A)
- **text:** Where processing is carried out on a controller's behalf, the
  controller must use only processors providing sufficient guarantees to
  implement appropriate technical and organisational measures meeting the
  Regulation's requirements and ensuring protection of data-subject rights.

### `gdpr-art-28-3-a`

- **provision:** Article 28(3)(a) — the processor acts only on documented
  instructions from the controller
- **text_form:** **verbatim**
- **text (EN):** "(a) processes the personal data only on documented instructions
  from the controller, including with regard to transfers of personal data to a
  third country or an international organisation, unless required to do so by
  Union or Member State law to which the processor is subject; in such a case,
  the processor shall inform the controller of that legal requirement before
  processing, unless that law prohibits such information on important grounds of
  public interest;"
- **notes:** This governs the **controller-to-processor** relationship: what an
  *external* processor may do with its controller's instructions. It is **not**
  the anchor for internal staff acting without proper authorization inside the
  controller's own organisation. That is **`gdpr-art-32-4`** ("any natural
  person acting under the authority of the controller… does not process it except
  on instructions from the controller"), which is the correct citation for that
  situation. The EDPB's own gloss is at
  `edpb-guidelines-07-2020.md` → `edpb-gl-07-2020-part-ii-1-3-1-4`.

### `gdpr-art-28-3-b`

- **provision:** Article 28(3)(b) — processor staff confidentiality
- **text_form:** **verbatim**
- **text (EN):** "(b) ensures that persons authorised to process the personal
  data have committed themselves to confidentiality or are under an appropriate
  statutory obligation of confidentiality;"
- **verified:** 2026-08-05 — the 2026-07-31 snapshot was cleared; re-fetched
  through the `r.jina.ai` proxy, still `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** The textual anchor for a processor-side confidentiality duty on
  staff with access to personal data. Note the disjunction: the commitment may
  be **contractual or statutory** — the provision does not itself require a
  written NDA, and it binds the *processor's* staff, not the controller's
  (for the controller's own staff see `gdpr-art-32-4`).

### `gdpr-art-28-3-c`

- **provision:** Article 28(3)(c) — security measures pursuant to Article 32
- **text_form:** **verbatim**
- **text (EN):** "(c) takes all measures required pursuant to Article 32;"
- **verified:** 2026-08-05 — the 2026-07-31 snapshot was cleared; re-fetched
  through the `r.jina.ai` proxy, still `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** The processor-side flow-down of the **whole** of Art. 32 — "all
  measures required pursuant to Article 32" is unqualified. It reads together
  with the controller-side security anchors in this corpus
  (`gdpr-art-32-1-b` — CIA plus resilience — and `gdpr-art-32-4` — processing
  only on instructions) and with the processor's assistance duty in
  `gdpr-art-28-3-f`. This is the clause a DPA's "security" section implements;
  the measure-level detail lives in Art. 32, not here.

### `gdpr-art-28-3-d`

- **provision:** Article 28(3)(d) — engaging another processor
- **text_form:** **verbatim**
- **text (EN):** "(d) respects the conditions referred to in paragraphs 2 and 4
  for engaging another processor;"
- **verified:** 2026-08-05 — the 2026-07-31 snapshot was cleared; re-fetched
  through the `r.jina.ai` proxy, still `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** Reads together with **Art. 28(2)** (prior specific **or general
  written authorisation**, and the information duty for additions/replacements
  of sub-processors) and **Art. 28(4)** (the flow-down of the same obligations
  onto the sub-processor by contract, with the initial processor remaining
  fully liable). This is the provision a processor's published sub-processor
  list is exercised against.

### `gdpr-art-28-3-e`

- **provision:** Article 28(3)(e) — assisting the controller with data-subject
  rights
- **text_form:** **verbatim**
- **text (EN):** "(e) taking into account the nature of the processing, assists
  the controller by appropriate technical and organisational measures, insofar
  as this is possible, for the fulfilment of the controller's obligation to
  respond to requests for exercising the data subject's rights laid down in
  Chapter III;"
- **verified:** 2026-08-05 — the 2026-07-31 snapshot was cleared; re-fetched
  through the `r.jina.ai` proxy, still `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** The processor-side mirror of the Chapter III rights the corpus
  already carries as controller obligations — `gdpr-art-15` (access),
  `gdpr-art-17-1` (erasure), `gdpr-art-20` (portability). The processor's duty
  is **assistance, bounded by what is possible** ("insofar as this is
  possible") and by the nature of the processing — it is not a duty to answer
  data-subject requests on the controller's behalf.

### `gdpr-art-28-3-f`

- **provision:** Article 28(3)(f) — assistance with the controller's compliance
  obligations, Articles 32 to 36
- **text_form:** **verbatim**
- **text (EN):** "(f) assists the controller in ensuring compliance with the
  obligations pursuant to Articles 32 to 36 taking into account the nature of
  processing and the information available to the processor;"
- **verified:** 2026-08-05 — the 2026-07-31 snapshot was cleared; re-fetched
  through the `r.jina.ai` proxy, still `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** The processor's assistance duty spans **Arts. 32–36**: security
  (32), breach notification to the authority (33), breach communication to data
  subjects (34), DPIA (35) and **prior consultation (36)** — every one of which
  this corpus carries as a controller obligation (`gdpr-art-32-1-b`,
  `gdpr-art-32-4`, `gdpr-art-33-1`, `gdpr-art-33-3`, `gdpr-art-33-5`,
  `gdpr-art-34`, `gdpr-art-35-1-3`, `gdpr-art-35-4`, `gdpr-art-36`). The duty
  is bounded twice — "taking into account the nature of processing" and "the
  information available to the processor" — the processor **assists** in
  ensuring compliance, it does not guarantee it. This is the textual hook for
  the DPA's breach/DPIA/consultation assistance clauses.

### `gdpr-art-28-3-g`

- **provision:** Article 28(3)(g) — return or deletion at the end of services
- **text_form:** **verbatim**
- **text (EN):** "(g) at the choice of the controller, deletes or returns all
  the personal data to the controller after the end of the provision of
  services relating to processing, and deletes existing copies unless Union or
  Member State law requires storage of the personal data;"
- **verified:** 2026-08-05 — the 2026-07-31 snapshot was cleared; re-fetched
  through the `r.jina.ai` proxy, still `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** The return/deletion point: the **controller** chooses delete or
  return; either way the processor must delete existing copies unless Union or
  Member State law requires storage. Two sharp edges. **(1) There is no
  Art. 28(3)(i).** The first subparagraph of Art. 28(3) has points (a)–(h)
  only — verified against the full fetched text 2026-08-05; the return/deletion
  obligation **is point (g)**, and a citation of "28(3)(i)" would be a
  fabrication. **(2) The "unless … law requires storage" carve-out** is the
  textual hook for a processor's lawful retention after service ends (e.g.
  Italian accounting-retention duties — `it-cc-art-2220` and the DPR-based
  duties in `../national/it-accounting-retention.md`); it excuses storage, not processing,
  and what each instrument requires is a determination for the controller, not this
  entry's.

### `gdpr-art-28-3-h`

- **provision:** Article 28(3)(h) — minimum contract content
- **text_form:** **verbatim**
- **text (EN):** "(h) makes available to the controller all information necessary
  to demonstrate compliance with the obligations laid down in this Article and
  allow for and contribute to audits, including inspections, conducted by the
  controller or another auditor mandated by the controller."
- **notes:** Point (h) is an **audit right the controller holds against its
  processor**, exercised through the DPA. It **cannot** be authority for an
  *internal* audit-trail or access-logging gap inside the controller's own
  systems — it says nothing about what a controller must log about its own
  staff. **The correct anchors for an internal-logging finding are
  `gdpr-art-5-1-f`, `gdpr-art-24` and `gdpr-art-32-1-b`; for the
  breach-reconstruction capability specifically, `gdpr-art-33-3`.**

## Records, security, breach

### `gdpr-art-30-1`

- **provision:** Article 30(1) and 30(2) — records of processing activities
  (controller side and processor side)
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (Group A)
- **text:** Each controller (and its representative, where applicable) must
  maintain a record of processing activities under its responsibility,
  containing controller/DPO contact details, purposes, categories of data
  subjects and of personal data, categories of recipients (including in third
  countries), international transfers and their safeguards, envisaged erasure
  time limits where possible, and a general description of the Article 32(1)
  security measures where possible. Paragraph 2 sets the parallel, shorter
  record a **processor** must keep.

### `gdpr-art-30-5`

- **provision:** Article 30(5) — the fewer-than-250-employees carve-out
- **text_form:** **verbatim**
- **text (EN):** "The obligations referred to in paragraphs 1 and 2 shall not
  apply to an enterprise or organisation employing fewer than 250 persons
  **unless** the processing it carries out is likely to result in a risk to the
  rights and freedoms of data subjects, the processing is not occasional, or the
  processing includes special categories of data…"
- **notes:** **New in 2026-07-31 — this threshold was not in the corpus at all**,
  and it is a material scoping fact for a smaller controller or processor. Read
  the three "unless" limbs carefully before relying on it: **routine, non-
  occasional business processing defeats the carve-out**, which is how most
  controllers under 250 employees still owe the record. Do **not** confuse this
  250-employee figure with the NIS2 size gate's 250-employee figure
  (`eu-scope-definitions.md`) — different instruments, different tests, same
  number, and conflating them is an easy and invisible error.

### `gdpr-art-32-1-b`

- **provision:** Article 32(1)(b) — security of processing
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (Group A; all four paragraphs were fetched, and
  paragraph 1's (a)–(d) breakdown — pseudonymisation/encryption; CIA plus
  resilience; restoration timeliness; regular testing — is individually
  addressable in the retained snapshot if a future citation needs one sub-point)
- **text:** Controller and processor must ensure, as appropriate, the ongoing
  confidentiality, integrity, availability and resilience of processing systems
  and services.

### `gdpr-art-32-4`

- **provision:** Article 32(4)
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (Group A)
- **text:** Controller and processor must ensure that any natural person acting
  under their authority who has access to personal data does not process it
  except on instructions from the controller, unless required to do so by Union
  or Member State law.
- **notes:** **This — not Art. 28(3)(a) — is the anchor for an
  internal-authorization finding.** See `gdpr-art-28-3-a`.

### `gdpr-art-33-1`

- **provision:** Article 33(1) — notification of a breach to the supervisory
  authority
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (Group A; all five paragraphs fetched)
- **text:** On becoming aware of a personal data breach, the controller must
  notify the competent supervisory authority without undue delay and, where
  feasible, not later than 72 hours after becoming aware of it, unless the
  breach is unlikely to result in a risk to the rights and freedoms of natural
  persons; a notification made later than 72 hours must be accompanied by the
  reasons for the delay.
- **notes:** A common mis-citation, worth stating plainly: a requirement that a breach be
  "**reconstructable** within 72 hours" is **not** textual. It is a practical
  consequence of this duty and must be written as an inference, never quoted as
  if Article 33 said it. **The textual hook for that capability is 33(3)(a)** —
  see the next entry.

### `gdpr-art-33-3`

- **provision:** Article 33(3) — what a breach notification must contain
- **text_form:** **verbatim**
- **text (EN):** "3. The notification referred to in paragraph 1 shall at least:
  (a) describe the nature of the personal data breach including where possible,
  **the categories and approximate number of data subjects concerned** and the
  categories and approximate number of personal data records concerned;
  (b) communicate the name and contact details of the data protection officer or
  other contact point where more information can be obtained; (c) describe the
  likely consequences of the personal data breach; (d) describe the measures
  taken or proposed to be taken by the controller to address the personal data
  breach, including, where appropriate, measures to mitigate its possible adverse
  effects."
- **notes:** **Point (a) is the correct, narrow, defensible citation for what an
  absent internal audit trail actually costs.** A controller that cannot
  determine "the categories and approximate number of data subjects concerned"
  because it lacks the logging to reconstruct who accessed what has a **concrete
  Art. 33(3)(a) capability gap** — not a free-floating "good practice"
  observation, and not an Art. 28(3) issue (a different relationship entirely).

### `gdpr-art-33-5`

- **provision:** Article 33(5) — the internal breach register
- **text_form:** **verbatim**
- **text (EN):** "5. The controller shall document any personal data breaches,
  comprising the facts relating to the personal data breach, its effects and the
  remedial action taken. That documentation shall enable the supervisory
  authority to verify compliance with this Article."
- **notes:** This duty applies to **every** breach, including those not notified
  because they were unlikely to result in a risk. "We decided not to notify" is
  itself a record this paragraph requires.

### `gdpr-art-34`

- **provision:** Article 34 — "Communication of a personal data breach to the
  data subject"
- **text_form:** **verbatim** (all four paragraphs)
- **text (EN):** "1. When the personal data breach is likely to result in a high
  risk to the rights and freedoms of natural persons, the controller shall
  communicate the personal data breach to the data subject without undue delay.
  2. The communication to the data subject referred to in paragraph 1 of this
  Article shall describe in clear and plain language the nature of the personal
  data breach and contain at least the information and measures referred to in
  points (b), (c) and (d) of Article 33(3). 3. The communication to the data
  subject referred to in paragraph 1 shall not be required if any of the
  following conditions are met: (a) the controller has implemented appropriate
  technical and organisational protection measures, and those measures were
  applied to the personal data affected by the personal data breach, in
  particular those that render the personal data unintelligible to any person
  who is not authorised to access it, such as encryption; (b) the controller has
  taken subsequent measures which ensure that the high risk to the rights and
  freedoms of data subjects referred to in paragraph 1 is no longer likely to
  materialise; (c) it would involve disproportionate effort. In such a case,
  there shall instead be a public communication or similar measure whereby the
  data subjects are informed in an equally effective manner. 4. If the
  controller has not already communicated the personal data breach to the data
  subject, the supervisory authority, having considered the likelihood of the
  personal data breach resulting in a high risk, may require it to do so or may
  decide that any of the conditions referred to in paragraph 3 are met."
- **verified:** 2026-08-05 — the 2026-07-31 snapshot was cleared; re-fetched
  through the `r.jina.ai` proxy, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** The **third limb of the breach triad** with `gdpr-art-33-1` (to
  the authority, 72 hours) and `gdpr-art-33-3` (content). Art. 34 gates
  **data-subject** notification on a **high-risk** threshold — higher than
  Art. 33(1)'s "likely to result in a risk" — and Art. 34(3) carries three
  exemptions: encryption or equivalent rendering unintelligible, subsequent
  measures that neutralise the high risk, and disproportionate effort (with a
  public-communication substitute). **The keyed asymmetry to remember:** a
  breach that clears the Art. 33(1) bar but not the Art. 34(1) bar is notified
  to the authority but **not** to data subjects. Whether any given breach meets
  the high-risk threshold is a fact-specific determination for the controller;
  this entry owns the statute only.

### `gdpr-art-35-1-3`

- **provision:** Article 35(1) and 35(3) — data protection impact assessment
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (Group A; all eleven paragraphs fetched)
- **text:** A DPIA is required before processing that is likely to result in a
  high risk to the rights and freedoms of natural persons, in particular where
  new technologies are used, having regard to the nature, scope, context and
  purposes of the processing. Paragraph 3 lists non-exhaustive mandatory cases:
  (a) systematic and extensive evaluation of personal aspects based on automated
  processing, including profiling, producing legal or similarly significant
  effects; (b) large-scale processing of Article 9 special-category or
  Article 10 criminal-conviction data; (c) systematic large-scale monitoring of
  a publicly accessible area.
- **notes:** Art. 35(3)'s three listed cases are **non-exhaustive**, so failing
  to match any of them is not by itself a finding that no DPIA is required —
  the general Art. 35(1) high-risk test still applies. A supervisory
  authority's own national list (the Art. 35(4) basis, next entry) adds further
  mandatory cases: **read the applicable national list before concluding "no
  DPIA needed"** — one retrieved example is carried at
  `../case-law/index.md` → `garante-elenco-dpia-2018`.

### `gdpr-art-35-4`

- **provision:** Article 35(4) — the supervisory authority's own DPIA list
- **text_form:** **verbatim**
- **text (EN):** "The supervisory authority shall establish and make public a
  list of the kind of processing operations which are subject to the requirement
  for a data protection impact assessment…"
- **notes:** **This is the legal basis for the Garante's list**
  (`garante-elenco-dpia-2018`). A national list supplements Art. 35(3); it does
  not replace the general high-risk test, and being absent from it is never by
  itself a complete answer.

### `gdpr-art-36`

- **provision:** Article 36 — "Prior consultation" with the supervisory
  authority
- **text_form:** **verbatim** (all five paragraphs)
- **text (EN):** "1. The controller shall consult the supervisory authority
  prior to processing where a data protection impact assessment under Article
  35 indicates that the processing would result in a high risk in the absence
  of measures taken by the controller to mitigate the risk. 2. Where the
  supervisory authority is of the opinion that the intended processing referred
  to in paragraph 1 would infringe this Regulation, in particular where the
  controller has insufficiently identified or mitigated the risk, the
  supervisory authority shall, within period of up to eight weeks of receipt of
  the request for consultation, provide written advice to the controller and,
  where applicable to the processor, and may use any of its powers referred to
  in Article 58. That period may be extended by six weeks, taking into account
  the complexity of the intended processing. The supervisory authority shall
  inform the controller and, where applicable, the processor, of any such
  extension within one month of receipt of the request for consultation
  together with the reasons for the delay. Those periods may be suspended until
  the supervisory authority has obtained information it has requested for the
  purposes of the consultation. 3. When consulting the supervisory authority
  pursuant to paragraph 1, the controller shall provide the supervisory
  authority with: (a) where applicable, the respective responsibilities of the
  controller, joint controllers and processors involved in the processing, in
  particular for processing within a group of undertakings; (b) the purposes
  and means of the intended processing; (c) the measures and safeguards
  provided to protect the rights and freedoms of data subjects pursuant to this
  Regulation; (d) where applicable, the contact details of the data protection
  officer; (e) the data protection impact assessment provided for in Article
  35; and (f) any other information requested by the supervisory authority. 4.
  Member States shall consult the supervisory authority during the preparation
  of a proposal for a legislative measure to be adopted by a national
  parliament, or of a regulatory measure based on such a legislative measure,
  which relates to processing. 5. Notwithstanding paragraph 1, Member State law
  may require controllers to consult with, and obtain prior authorisation from,
  the supervisory authority in relation to processing by a controller for the
  performance of a task carried out by the controller in the public interest,
  including processing in relation to social protection and public health."
- **verified:** 2026-08-05 — the 2026-07-31 snapshot was cleared; re-fetched
  through the `r.jina.ai` proxy, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** The **prior-consultation** obligation: it is triggered where a
  DPIA "indicates that the processing would result in a high risk **in the
  absence of measures taken by the controller to mitigate the risk**" — the
  mitigation design in the DPIA is what can avoid the duty. Para. 2 gives the
  authority a **maximum eight-week clock** (extendable by six weeks, on notice
  within one month), suspendable while it awaits requested information. Para. 3
  lists the six items the consultation must carry; para. 4 addresses Member
  States' own legislative measures; para. 5 is the Member-State-law
  **prior-authorisation** channel. The processor-side assistance hook for this
  article is `gdpr-art-28-3-f` ("Articles 32 to 36"). **Proxy artifact flagged:
  the fetched rendering reads "within period of up to eight weeks" in para. 2;
  the published OJ text reads "within a period of up to eight weeks"** — the
  dropped article appears to be a proxy rendering artifact, and the entry is
  transcribed as fetched per the corpus's no-fabrication rule. Restore "a"
  when quoting the official wording.

## Certification

### `gdpr-art-42`

- **provision:** Article 42 — certification mechanisms
- **text_form:** normalized summary
- **text:** Encourages the establishment of data-protection certification
  mechanisms, seals and marks to demonstrate compliance; under Article 42(4)
  certification does not reduce the controller's or processor's responsibility
  for compliance.
- **official_url:** as at the top of this page (EUR-Lex CELEX:32016R0679).
- **consulted:** https://gdpr-text.com/read/article-42/ (unofficial consolidated
  text) — **verification_grade:** `secondary-corroborated`. **Weaker sourcing
  than the rest of this page**: it was read from an unofficial consolidation,
  not the OJ mirror. Source the exact text from EUR-Lex before citing.
- **language_version:** English, unofficial consolidation (edition as
  republished by the secondary source; not traced to an OJ original or
  consolidated id).
- **verified:** 2026-07-31
- **legal_status:** `in force`
- **notes:** Whether ISO/IEC 27001 or 27701 constitute an Art. 42 certification
  is a separate question, and it is **no longer open in the "unresolved" sense**:
  it is now recorded as a **verified absence** — see
  `iso-gdpr-art-42-relationship` in `../international/iso-27001.md`. **No EDPB decision equates
  ISO/IEC 27001 with an Art. 42 certification**; the EDPB approves separately
  designed GDPR criteria sets instead. Still do not assert equivalence.
  **Edition hazard on this article:** the 2018 corrigendum rewrites Art. 42(7),
  replacing "requirements" with "criteria" in the renewal and withdrawal
  conditions (its full reach is listed in the Group A standing fields above).
  This entry summarizes paras. 1 and 4 only, which the corrigendum does not
  touch, but its source edition was never traced, so a pass that needs
  para. 7 reads it from the consolidated text.

## International transfers

### `gdpr-art-44`

- **provision:** Article 44 — general principle for transfers
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (Group A; no new substance, provenance only)
- **text:** Any transfer of personal data to a third country or international
  organisation, including onward transfers, may take place only if the
  controller and processor comply with the conditions of Chapter V, so that the
  level of protection guaranteed by the Regulation is not undermined.

### `gdpr-art-45`

- **provision:** Article 45 — "Transfers on the basis of an adequacy decision"
  (all nine paragraphs)
- **text_form:** **verbatim**
- **text (EN, paras. 1 and 3 — the operative structure):** "1. A transfer of
  personal data to a third country or an international organisation may take
  place where the Commission has decided that the third country, a territory or
  one or more specified sectors within that third country, or the international
  organisation in question ensures an adequate level of protection. Such a
  transfer shall not require any specific authorisation. … 3. The Commission,
  after assessing the adequacy of the level of protection, may decide, by means
  of implementing act, that a third country, a territory or one or more
  specified sectors within a third country, or an international organisation
  ensures an adequate level of protection within the meaning of paragraph 2 of
  this Article. The implementing act shall provide for a mechanism for a
  periodic review, at least every four years, which shall take into account all
  relevant developments in the third country or international organisation. The
  implementing act shall specify its territorial and sectoral application and,
  where applicable, identify the supervisory authority or authorities referred
  to in point (b) of paragraph 2 of this Article. The implementing act shall be
  adopted in accordance with the examination procedure referred to in Article
  93(2)."
- **text (EN, the remaining paragraphs, structure only):** para. 2 lists the
  three assessment elements (rule of law and redress (a), an independent
  supervisory authority with enforcement powers (b), international commitments
  (c)); para. 4 puts the Commission under an ongoing monitoring duty; para. 5
  empowers repeal/amendment/suspension where adequacy is lost, with **no
  retro-active effect**; para. 6 requires consultations; para. 7 preserves
  transfers under Arts. 46–49 after a para. 5 decision; para. 8 requires a
  published list of adequacy decisions; para. 9 grandfathers Directive
  95/46/EC-era decisions until amended, replaced or repealed.
- **verified:** 2026-08-05 — transcribed from the retained 2026-08-05 EUR-Lex EN
  snapshot, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** **The adequacy basis, now on primary text.** Para. 2(b) — "one or
  more independent supervisory authorities" in the recipient country — is the
  provision the EU–US DPF litigation turns on (`eu-us-dpf-adequacy.md`,
  `in force — under appeal`). Para. 7 is the practical safety net: loss of
  adequacy does **not** retro-actively invalidate transfers, which then rest on
  Arts. 46–49. Para. 8's published list is where the EU–US DPF decision
  (`eu-dpf-adequacy-2023-1795`) sits. The Commission's SCC decision
  (`scc-2021-914`) is the Art. 46(2)(c) sibling of this article — see
  `scc-2021-914.md`.

### `gdpr-art-46-1-2c`

- **provision:** Article 46(1) and 46(2)(c) — appropriate safeguards
- **text_form:** **normalized summary** — a faithful restatement, **not the law's words; do not quote it**. Provenance of the fetch (Group A; no new substance, provenance only)
- **text:** In the absence of an adequacy decision, a transfer may take place
  only if appropriate safeguards are provided and enforceable data-subject
  rights and effective legal remedies are available; standard contractual
  clauses adopted by the Commission are one of the listed safeguards.
- **notes:** The common ordering for a third-country processor is adequacy
  first, standard contractual clauses as the fallback where no adequacy
  decision covers the transfer. The clause set itself is carried at
  `scc-2021-914.md`; an adequacy decision and its contested status at
  `eu-us-dpf-adequacy.md`.

### `gdpr-art-47`

- **provision:** Article 47 — "Binding corporate rules" (all three paragraphs)
- **text_form:** **verbatim**
- **text (EN, paras. 1 and 2 — the structure):** "1. The competent supervisory
  authority shall approve binding corporate rules in accordance with the
  consistency mechanism set out in Article 63, provided that they: (a) are
  legally binding and apply to and are enforced by every member concerned of
  the group of undertakings, or group of enterprises engaged in a joint
  economic activity, including their employees; (b) expressly confer
  enforceable rights on data subjects with regard to the processing of their
  personal data; and (c) fulfil the requirements laid down in paragraph 2.
  2. The binding corporate rules referred to in paragraph 1 shall specify at
  least: (a) the structure and contact details of the group of undertakings, or
  group of enterprises engaged in a joint economic activity and of each of its
  members; (b) the data transfers or set of transfers, including the categories
  of personal data, the type of processing and its purposes, the type of data
  subjects affected and the identification of the third country or countries in
  question; (c) their legally binding nature, both internally and externally;
  (d) the application of the general data protection principles, in particular
  purpose limitation, data minimisation, limited storage periods, data quality,
  data protection by design and by default, legal basis for processing,
  processing of special categories of personal data, measures to ensure data
  security, and the requirements in respect of onward transfers to bodies not
  bound by the binding corporate rules; (e) the rights of data subjects in
  regard to processing and the means to exercise those rights, including the
  right not to be subject to decisions based solely on automated processing,
  including profiling in accordance with Article 22, the right to lodge a
  complaint with the competent supervisory authority and before the competent
  courts of the Member States in accordance with Article 79, and to obtain
  redress and, where appropriate, compensation for a breach of the binding
  corporate rules; (f) the acceptance by the controller or processor
  established on the territory of a Member State of liability for any breaches
  of the binding corporate rules by any member concerned not established in the
  Union; the controller or the processor shall be exempt from that liability,
  in whole or in part, only if it proves that that member is not responsible
  for the event giving rise to the damage; (g) how the information on the
  binding corporate rules, in particular on the provisions referred to in
  points (d), (e) and(f) of this paragraph is provided to the data subjects in
  addition to Articles 13 and 14; (h) the tasks of any data protection officer
  designated in accordance with Article 37 or any other person or entity in
  charge of the monitoring compliance with the binding corporate rules within
  the group of undertakings, or group of enterprises engaged in a joint
  economic activity, as well as monitoring training and complaint-handling;
  (i) the complaint procedures; (j) the mechanisms within the group of
  undertakings, or group of enterprises engaged in a joint economic activity
  for ensuring the verification of compliance with the binding corporate rules.
  Such mechanisms shall include data protection audits and methods for ensuring
  corrective actions to protect the rights of the data subject. Results of such
  verification should be communicated to the person or entity referred to in
  point(h) and to the board of the controlling undertaking of a group of
  undertakings, or of the group of enterprises engaged in a joint economic
  activity, and should be available upon request to the competent supervisory
  authority; (k) the mechanisms for reporting and recording changes to the
  rules and reporting those changes to the supervisory authority; (l) the
  cooperation mechanism with the supervisory authority to ensure compliance by
  any member of the group of undertakings, or group of enterprises engaged in a
  joint economic activity, in particular by making available to the
  supervisory authority the results of verifications of the measures referred
  to in point (j); (m) the mechanisms for reporting to the competent
  supervisory authority any legal requirements to which a member of the group
  of undertakings, or group of enterprises engaged in a joint economic activity
  is subject in a third country which are likely to have a substantial adverse
  effect on the guarantees provided by the binding corporate rules; and (n) the
  appropriate data protection training to personnel having permanent or regular
  access to personal data." Para. 3 empowers the Commission to specify, by
  implementing act, the format and procedures for the exchange of information
  on BCRs between controllers, processors and supervisory authorities.
- **verified:** 2026-08-05 — transcribed from the retained 2026-08-05 EUR-Lex EN
  snapshot, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** **The intra-group alternative to SCCs** under Art. 46(2)(b):
  Commission-approved, legally-binding intra-group codes. The **fourteen-point
  minimum content list** in para. 2 is the shopping list a BCR application must
  satisfy, and its point (e) explicitly pulls in Art. 22, Art. 77 and Art. 79 —
  the data-subject-facing provisions this corpus now carries. **Proxy artifact
  flagged, transcribed as fetched:** para. 2(g) renders "points (d), (e) and(f)"
  and "point(h)" without spaces; the published OJ text reads "points (d), (e)
  and (f)" and "point (h)". A single-entity controller has no group to bind, so
  this route is inapplicable to one; where it does apply, it is the reference a
  processing agreement's group-member clauses have to satisfy.

### `gdpr-art-49-1`

- **provision:** Article 49(1) — derogations for specific situations
- **text_form:** normalized summary
- **text:** In the absence of an adequacy decision or of Article 46 safeguards, a
  transfer may take place only under the listed derogations (explicit consent,
  contract necessity, and the others enumerated).
- **consulted:** https://www.privacy-regulation.eu/it/49.htm
- **notes:** A narrow, last-resort basis. Not a substitute for adequacy or SCCs.

## Remedies and liability

### `gdpr-art-77`

- **provision:** Article 77 — "Right to lodge a complaint with a supervisory
  authority" (both paragraphs)
- **text_form:** **verbatim**
- **text (EN):** "1. Without prejudice to any other administrative or judicial
  remedy, every data subject shall have the right to lodge a complaint with a
  supervisory authority, in particular in the Member State of his or her
  habitual residence, place of work or place of the alleged infringement if the
  data subject considers that the processing of personal data relating to him
  or her infringes this Regulation. 2. The supervisory authority with which the
  complaint has been lodged shall inform the complainant on the progress and
  the outcome of the complaint including the possibility of a judicial remedy
  pursuant to Article 78."
- **verified:** 2026-08-05 — transcribed from the retained 2026-08-05 EUR-Lex EN
  snapshot, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** **The complaint right** that the information duties must disclose:
  it is one of the eight content items of `gdpr-art-15`, Art. 15(1)(f), and the
  Art. 13(2)(d)/14(2)(e) notice element, and `gdpr-art-47`, Art. 47(2)(e),
  carries it into BCR content. In Italy the receiving authority is the Garante
  (the authority for the DPIA list in `../case-law/index.md` → `garante-elenco-dpia-2018`). "Without
  prejudice to any other administrative or judicial remedy" — the right is
  cumulative, not exclusive.

### `gdpr-art-82`

- **provision:** Article 82 — "Right to compensation and liability" (all six
  paragraphs)
- **text_form:** **verbatim**
- **text (EN):** "1. Any person who has suffered material or non-material damage
  as a result of an infringement of this Regulation shall have the right to
  receive compensation from the controller or processor for the damage
  suffered. 2. Any controller involved in processing shall be liable for the
  damage caused by processing which infringes this Regulation. A processor
  shall be liable for the damage caused by processing only where it has not
  complied with obligations of this Regulation specifically directed to
  processors or where it has acted outside or contrary to lawful instructions
  of the controller. 3. A controller or processor shall be exempt from
  liability under paragraph 2 if it proves that it is not in any way
  responsible for the event giving rise to the damage. 4. Where more than one
  controller or processor, or both a controller and a processor, are involved
  in the same processing and where they are, under paragraphs 2 and 3,
  responsible for any damage caused by processing, each controller or processor
  shall be held liable for the entire damage in order to ensure effective
  compensation of the data subject. 5. Where a controller or processor has, in
  accordance with paragraph 4, paid full compensation for the damage suffered,
  that controller or processor shall be entitled to claim back from the other
  controllers or processors involved in the same processing that part of the
  compensation corresponding to their part of responsibility for the damage, in
  accordance with the conditions set out in paragraph 2. 6. Court proceedings
  for exercising the right to receive compensation shall be brought before the
  courts competent under the law of the Member State referred to in Article
  79(2)."
- **verified:** 2026-08-05 — transcribed from the retained 2026-08-05 EUR-Lex EN
  snapshot, `proxy-sourced`.
- **language_version:** English only (IT not captured in this pass)
- **notes:** **The compensation right**: material **or non-material** damage
  (non-material includes the distress/control-loss class of damage the CJEU has
  held recoverable), against controller or processor. Para. 2 draws the
  **controller/processor liability split** — a processor is liable only for
  its own breaches or acting outside/contrary to the controller's lawful
  instructions (the mirror of `gdpr-art-28-3-a` and `gdpr-art-32-4`). Para. 3
  carries a **defence**: proof of non-responsibility. Para. 4 makes liability
  **joint and several toward the data subject** (each responsible party liable
  for the entire damage), with para. 5's **contribution claims** between the
  parties — the statutory basis for the cross-liability and indemnity clauses
  found in a data processing agreement. Para. 6 routes the forum through
  Art. 79(2).

## Specific processing situations

Chapter IX of the Regulation, "Provisions relating to specific processing
situations". Its articles are **enabling clauses addressed to Member States**
rather than obligations on a controller, which is the one thing a citation from
this section must carry with it.

### `gdpr-art-87`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 87, "Processing of the national identification number",
  in Chapter IX. The article is a single unnumbered paragraph of two sentences.
- **text_form:** **verbatim**
- **text (EN):** "Member States may further determine the specific conditions
  for the processing of a national identification number or any other identifier
  of general application. In that case the national identification number or any
  other identifier of general application shall be used only under appropriate
  safeguards for the rights and freedoms of the data subject pursuant to this
  Regulation."
- **official_url:** act as adopted, OJ L 119, 4.5.2016, p. 1 —
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated text —
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** both editions retrieved on 2026-09-22 from the Publications
  Office of the European Union's own CELLAR resource endpoint
  (`https://publications.europa.eu/resource/celex/32016R0679` and
  `https://publications.europa.eu/resource/celex/02016R0679-20160504`,
  content-negotiated with `Accept: application/xhtml+xml` and
  `Accept-Language: eng`), each written to a file and read from the file rather
  than summarized in flight — **verification_grade:** `primary-fetched`. That
  endpoint is the publisher's own repository, not a proxy or a mirror. The
  `eur-lex.europa.eu` front end was re-probed in the same pass and still refuses
  non-browser clients: HTTP 202, an `x-amzn-waf-action: challenge` header, and an
  empty body.
- **language_version:** English. **Both editions were read and compared**: the
  act as adopted, CELEX `32016R0679`, and the **consolidated** text, CELEX
  `02016R0679-20160504`, consolidated **as at 4 May 2016** and stamped
  `02016R0679 — EN — 04.05.2016 — 000.002`, whose header records the one
  correction to date, the Corrigendum at OJ L 127, 23.5.2018, p. 2. **Article 87
  reads character-for-character the same in the two**, so this entry is citable
  on either, and the corrigendum, whose full reach is listed in the Group A
  standing fields above, does not touch it.
- **verified:** 2026-09-22
- **legal_status:** `in force`. Taken from the publisher rather than assumed: the
  CELLAR metadata notice for CELEX `32016R0679`, retrieved in the same pass,
  carries `RESOURCE_LEGAL_IN-FORCE` with the value `true`, an end-of-validity
  date of the open-ended `9999-12-31` sentinel, entry into force 24 May 2016 and
  date of application 25 May 2018.
- **notes — what a consumer must not over-claim, and it is the whole of the
  article.** This provision **grounds no obligation and no prohibition on its
  own.** Its first sentence is a permission addressed to Member States; its
  second bites only where a Member State has exercised that permission, and then
  binds whatever conditions that State laid down. A citation of Art. 87 alone
  therefore supports no conclusion about any particular identifier in any
  particular country. What is enforceable is the **national measure**, and a
  national measure lives in this corpus's `../national/` scope or it is not
  citable from here at all. Whether any given Member State has adopted one was
  **not searched in this pass**, so the absence of a national page beside this
  entry is an unexamined gap rather than a verified absence. Two adjacent
  distinctions the wording itself makes: the article reaches "any other
  identifier of general application" and not only a state-issued personal number,
  and it says "appropriate safeguards" without naming any, so it defers the
  content of those safeguards to the national measure and to the Regulation's own
  Arts. 5, 25 and 32 rather than supplying it.

### `gdpr-art-88`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 88, "Processing in the context of employment", in
  Chapter IX, paras. 1–3 (the whole article)
- **text_form:** **verbatim**
- **text (EN):** "1. Member States may, by law or by collective agreements,
  provide for more specific rules to ensure the protection of the rights and
  freedoms in respect of the processing of employees' personal data in the
  employment context, in particular for the purposes of the recruitment, the
  performance of the contract of employment, including discharge of obligations
  laid down by law or by collective agreements, management, planning and
  organisation of work, equality and diversity in the workplace, health and
  safety at work, protection of employer's or customer's property and for the
  purposes of the exercise and enjoyment, on an individual or collective basis,
  of rights and benefits related to employment, and for the purpose of the
  termination of the employment relationship. 2. Those rules shall include
  suitable and specific measures to safeguard the data subject's human dignity,
  legitimate interests and fundamental rights, with particular regard to the
  transparency of processing, the transfer of personal data within a group of
  undertakings, or a group of enterprises engaged in a joint economic activity
  and monitoring systems at the work place. 3. Each Member State shall notify to
  the Commission those provisions of its law which it adopts pursuant to
  paragraph 1, by 25 May 2018 and, without delay, any subsequent amendment
  affecting them."
- **official_url:** act as adopted —
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated text —
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** both editions retrieved on 2026-10-14 from the Publications
  Office's CELLAR resource endpoint (the route recorded on `gdpr-art-87`), each
  written to a file and read from it; the `eur-lex.europa.eu` render fetched the
  same day carries the same text — **verification_grade:** `primary-fetched`
- **language_version:** English. **Both editions read and compared** — CELEX
  `32016R0679` as adopted and the **consolidated** CELEX `02016R0679-20160504`,
  as at 4 May 2016. The article reads the same in the two, and the corrigendum
  does not reach it (Group A standing fields above).
- **verified:** 2026-10-14
- **legal_status:** `in force`
- **notes:** like `gdpr-art-87`, an **enabling clause addressed to Member
  States**: it grounds no obligation on an employer by itself. What binds is the
  national rule adopted under it, by law or by collective agreement, and that
  rule is citable only from this corpus's `../national/` scope. The 25 May 2018
  date in para. 3 is the Member States' notification deadline to the
  Commission, not a compliance date for anyone processing employee data; do not
  reuse it as one. Whether a particular national provision was notified under
  para. 3 was not searched in this pass, so no national page here is asserted to
  be an Art. 88 measure.

### `gdpr-art-89-1`

- **instrument:** Regulation (EU) 2016/679 (GDPR) — *regulation*
- **provision:** Article 89, "Safeguards and derogations relating to processing
  for archiving purposes in the public interest, scientific or historical
  research purposes or statistical purposes" / "Garanzie e deroghe relative al
  trattamento a fini di archiviazione nel pubblico interesse, di ricerca
  scientifica o storica o a fini statistici", paragraph 1. Paragraphs 2–4 are
  `not recorded` here (read by `research-scout`, not transcribed).
- **text_form:** **verbatim**
- **text (EN, verbatim):**

  > 1. Processing for archiving purposes in the public interest, scientific or historical research purposes or statistical purposes, shall be subject to appropriate safeguards, in accordance with this Regulation, for the rights and freedoms of the data subject. Those safeguards shall ensure that technical and organisational measures are in place in particular in order to ensure respect for the principle of data minimisation. Those measures may include pseudonymisation provided that those purposes can be fulfilled in that manner. Where those purposes can be fulfilled by further processing which does not permit or no longer permits the identification of data subjects, those purposes shall be fulfilled in that manner.
- **text (IT, verbatim):**

  > 1. Il trattamento a fini di archiviazione nel pubblico interesse, di ricerca scientifica o storica o a fini statistici è soggetto a garanzie adeguate per i diritti e le libertà dell'interessato, in conformità del presente regolamento. Tali garanzie assicurano che siano state predisposte misure tecniche e organizzative, in particolare al fine di garantire il rispetto del principio della minimizzazione dei dati. Tali misure possono includere la pseudonimizzazione, purché le finalità in questione possano essere conseguite in tal modo. Qualora possano essere conseguite attraverso il trattamento ulteriore che non consenta o non consenta più di identificare l'interessato, tali finalità devono essere conseguite in tal modo.
- **official_url:** act as adopted, OJ L 119, 4.5.2016, p. 1:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32016R0679 ·
  consolidated:
  https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:02016R0679-20160504
- **consulted:** the Publications Office's CELLAR endpoint at `publications.europa.eu`, fetched with `curl` to files and read from the files on 2026-11-11: the act as adopted (`https://publications.europa.eu/resource/celex/32016R0679`, EN and IT) and the consolidated text (`https://publications.europa.eu/resource/celex/02016R0679-20160504`, EN and IT). Every quoted line was found, whitespace- and quote-normalised, in both the original and the consolidated file of its language — **verification_grade:** `primary-fetched`. **UNREVIEWED: not reviewed by a human.**
- **language_version:** English and Italian, **consolidated** text (headers EN
  `04.05.2016 — 000.002`, IT `04.05.2016 — 000.003`), compared with the
  **original** OJ text: the whole article reads the same in both editions of
  each language.
- **verified:** 2026-11-11
- **legal_status:** `in force` (whole-instrument status as at the page header; the in-force metadata was not re-queried on 2026-11-11)
- **notes:** The paragraph applies only to processing for the three purposes it names; it is not a general safeguard rule for other processing. It names pseudonymisation (`gdpr-art-4-5`) as a measure the safeguards *may* include, and makes processing that no longer permits identification mandatory where the purposes can be met that way. The compatibility presumption for further processing for these purposes sits in Art. 5(1)(b) (`gdpr-art-5-1-b`). Paragraphs 2–4 are `not recorded` here.

---

## Not transcribed — known coverage gaps

- **Arts. 4(7), 4(8), 4(11), 7, 42 and 49** carry Group B/C grades
  (`mirror-corroborated` / `secondary-corroborated`), not a text taken from the
  publisher's own rendering. Lifting them requires a **new fetch, recorded** — a
  verification grade is never raised without one.
- **Art. 4(1) and Art. 4(5)** are now recorded (`gdpr-art-4-1`, `gdpr-art-4-5`, Group E).
- **No Art. 28(3)(i) exists.** A verified absence, checked against the full
  fetched text: the subparagraph runs (a)-(h) only. Recorded so the next reader
  does not go looking for one.
- **The official OJ text itself**, which would lift the Group A entries from
  `proxy-sourced` to `primary-fetched`. Blocked at the time of writing by the
  publisher's WAF challenge against non-browser clients (HTTP 202 plus a WAF
  action header). The blockage is itself a durable fact — the next pass should
  not have to rediscover it. **Re-probed 2026-09-22, and it has gone stale in
  the helpful direction:** the `eur-lex.europa.eu` front end still answers 202
  with the challenge header, but the Publications Office's CELLAR resource
  endpoint at `publications.europa.eu` serves both editions to a plain
  content-negotiated request (the route recorded on `gdpr-art-87`). Group A can
  now be re-derived, article by article, from the publisher itself, and on
  2026-10-14 the `eur-lex.europa.eu` front end served the document directly as
  well. Until an entry is actually re-read that way and re-recorded with its own
  date, its grade stands where it is.
- **The rest of Chapter IX.** Arts. 85, 86, 89(2)–(4), 90 and 91 sit beside
  `gdpr-art-87` and `gdpr-art-88` in the fetched text and are `not recorded`
  here. Whether any national page in this corpus was adopted under a Chapter IX
  enabling clause was not established, so no such linkage is asserted.

## Neighbours

- `../_schema.md` — the entry contract, what each flag means, and **the
  amendment trap**.
- `edpb-guidelines-07-2020.md` — controller/processor qualification (**Part I
  §2.1**, not §1.3-1.4).
- `../national/it-accounting-retention.md` — an example of the national
  retention obligations `gdpr-art-17-3-b` defers to.
- `eprivacy-directive.md` — Art. 5(3), the separate terminal-equipment consent
  regime; `gdpr-art-6-1-f` is the adjacent lawful-basis question.
- `eu-scope-definitions.md` — where the *other* 250-employee threshold lives;
  see the warning on `gdpr-art-30-5`.
- `eu-us-dpf-adequacy.md` — an adequacy decision under Chapter V, and its
  pending appeal.
- `../case-law/index.md` — Breyer (IP addresses as personal data) and the rest.
- `edpb-wp248-dpia.md` — the supervisory guidance on `gdpr-art-35-1-3` and
  `gdpr-art-36`.
- `ai-act.md` — the AI Act, whose deployer duties cross-refer to Article 35.
- `edpb-guidelines-03-2026.md` — a consultation draft that reads `gdpr-art-14-5`(b).
- `a29wp-opinion-05-2014-anonymisation.md` — the supervisory opinion on
  anonymisation that reads the identifiability test `gdpr-recital-26` states.
- `mdr.md` — the medical-devices Regulation; `gdpr-art-9` Art. 9(2)(i) uses the
  term without defining it.
