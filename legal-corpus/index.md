# Legal corpus — the router

One row per instrument. This is to **statute** what `library-corpus/` is to
dependencies, and it exists for the same reason: memory of legal text drifts
exactly like memory of a library API.

- **Entry contract:** `_schema.md`. Read it before writing or citing anything —
  including **"The amendment trap"**, which is mandatory.
- **What belongs here and what never does:** `README.md`.
- **Written by** `docs-librarian`, ingested by `research-scout`, read by the
  base-roster legal agent, `agents/14-legal.md`.

**Provenance is graded per entry, never per page.** A page may hold a
primary-fetched verbatim article beside a withheld standard control. Read the
entry's own `text_form`, `verification_grade`, `verified` and `legal_status`
before citing it — a page-level claim about any of those is always wrong.

## Instruments

| Instrument | Kind | Page | Coverage |
|---|---|---|---|
| Regulation (EU) 2016/679 (**GDPR**) | regulation | [eu/gdpr.md](eu/gdpr.md) | material scope, core definitions (including personal data, processing, profiling, pseudonymisation and personal data breach) and the Recital 26 identifiability test, the Art. 5 principles, lawful bases and special categories, processing without identification and the Art. 12 modalities and response periods, the data-subject rights block, controller/processor obligations, records, security, breach notification, DPIA, certification, the Chapter V transfer regime, and the Art. 6(4) compatibility test, the Art. 14(5) exceptions, the Art. 23(1) restriction objectives, Art. 89(1) research safeguards, and the Art. 87 (national identification number) and Art. 88 (employment) enabling clauses |
| Regulation (EU) 2024/2847 (**CRA**) | regulation, **staggered application** | [eu/cra.md](eu/cra.md) | scope and product classes, open-source treatment, essential cybersecurity requirements, SBOM, vulnerability-handling and reporting duties, conformity assessment and CE marking, penalties — with per-obligation application dates |
| Regulation (EU) 2017/745 (**MDR**, medical devices) | regulation, **staggered application**, repeatedly amended | [eu/mdr.md](eu/mdr.md) | scope, the medical-device, accessory and intended-purpose definitions, the general application date (**the original and consolidated texts give different dates**), and the Annex I software and IT-security requirements; the classification rules and the transitional regime are recorded gaps |
| Regulation (EU) 2024/1689 (**AI Act**) | regulation, **staggered application**, amended | [eu/ai-act.md](eu/ai-act.md) | the amending act of 2026 and the application dates, scope, core definitions, AI literacy, the prohibited practices, high-risk classification and Annex III, provider and deployer obligations (**not yet applicable**), the fundamental rights impact assessment, transparency duties, general-purpose model duties, the right to explanation and penalties |
| Directive (EU) 2022/2555 (**NIS2**) | directive (+ transposing acts) | [eu/nis2.md](eu/nis2.md) | entity scope and sectors, risk-management measures, incident-reporting duties and their clock, governance and management liability, supervision and sanctions, plus national transposition linkage |
| Directive 2002/58/EC (**ePrivacy**) | directive | [eu/eprivacy-directive.md](eu/eprivacy-directive.md) | terminal-equipment storage and access (cookies and equivalents), confidentiality of communications — **original vs as-amended text is load-bearing here** |
| **EU scope definitions** (consumer / marketplace / SME thresholds) | directive + recommendation | [eu/eu-scope-definitions.md](eu/eu-scope-definitions.md) | the cross-cutting definitional anchors other instruments' scope tests point at, including the enterprise-size categories and their thresholds |
| Commission Implementing Decision (EU) 2023/1795 (**EU–US DPF adequacy**) | implementing decision | [eu/eu-us-dpf-adequacy.md](eu/eu-us-dpf-adequacy.md) | the adequacy basis for transfers to certified US organisations, its conditions, and its litigation history |
| Commission Implementing Decision (EU) 2021/914 (**SCCs**) | implementing decision | [eu/scc-2021-914.md](eu/scc-2021-914.md) | the four-module standard contractual clauses as the contractual transfer safeguard: module structure, operative articles, application dates, and what they replaced |
| **EDPB Guidelines 07/2020** (controller / processor) | supervisory guidance | [eu/edpb-guidelines-07-2020.md](eu/edpb-guidelines-07-2020.md) | the controller/processor/joint-controller qualification test and the processor-contract-content guidance — **guidance, not binding law; cite it as such** |
| **EDPB Guidelines 2/2023** (technical scope of ePrivacy Art. 5(3)) | supervisory guidance | [eu/edpb-guidelines-02-2023.md](eu/edpb-guidelines-02-2023.md) | when the terminal-equipment rule applies: the three criteria, that it reaches more than cookies, local processing, IP-only tracking and intermittent or mediated IoT reporting; **guidance, not binding law; it does not analyse the exemptions** |
| **EDPB Guidelines 03/2026** (web scraping for generative AI) | supervisory guidance, **consultation draft** | [eu/edpb-guidelines-03-2026.md](eu/edpb-guidelines-03-2026.md) | the Art. 14(5)(b) exception for individually informing data subjects of scraped data, the balancing exercise, the duty to publish the information, and publicly available data and consent; **guidance, not binding law and not final; UNREVIEWED** |
| **WP 248 rev.01** (data protection impact assessment) | supervisory guidance, endorsed by the EDPB | [eu/edpb-wp248-dpia.md](eu/edpb-wp248-dpia.md) | the nine high-risk criteria, when no assessment is required, timing and roles, acceptable content, prior consultation, and the EDPB's consultation-draft template; **guidance, not binding law** |
| Directive (EU) 2015/2366 (**PSD2**) | directive | [eu/psd2.md](eu/psd2.md) | the strong customer authentication block: the definition, the duty to apply it and its dynamic-linking rule, and the mandate for the technical standards; **national transposition not recorded** |
| Commission Delegated Regulation (EU) 2018/389 (**SCA RTS**) | regulation (delegated) | [eu/sca-rts-2018-389.md](eu/sca-rts-2018-389.md) | the authentication code, dynamic linking, the low-value and transaction-risk-analysis exemptions with the reference fraud-rate table, and the application dates |
| **A29WP Opinion 05/2014** on anonymisation techniques (WP216) | supervisory guidance, predecessor body | [eu/a29wp-opinion-05-2014-anonymisation.md](eu/a29wp-opinion-05-2014-anonymisation.md) | the identifiability test and the three criteria an effective anonymisation must defeat (singling out, linkability, inference), why pseudonymisation is a security measure and not anonymisation, and the per-technique residual-risk table — **guidance, not binding law, adopted under the repealed predecessor Directive; its standing under the present Regulation is an open question the page records rather than settles** |
| **ISO/IEC 27001** (and its companion standards) | standard | [international/iso-27001.md](international/iso-27001.md) | identity and current edition, the management-system clause structure, the Annex A control set and Statement of Applicability — **wording withheld; citable by identifier and title only** |
| **Case law & regulator decisions** | case-law / regulator-decision | [case-law/index.md](case-law/index.md) | court judgments and supervisory-authority decisions bearing on the instruments above, each with court/authority, docket and decision date — including verified absences; the CJEU rulings in C-446/21, C-798/24 and C-180/21 and the Garante/ACN password-storage guidelines are **UNREVIEWED** |
| **National: data-protection code** (IT) | national statute | [national/it-codice-privacy.md](national/it-codice-privacy.md) | the national adaptation of the data-protection regime: the age of a minor's consent to information society services, the guarantee-measures regime for genetic, biometric and health data (the measures themselves are a recorded gap), and the terminal-equipment/cookie provision that gives the ePrivacy rule national effect |
| **National: workers' statute** (IT) | national statute | [national/it-workers-statute.md](national/it-workers-statute.md) | the remote-control / employee-monitoring provision: permitted purposes, the collective-agreement or authority-authorisation gate, the work-tool carve-out, and the notice obligation |
| **National: accounting & tax retention** (IT) | national statute (multi-provision) | [national/it-accounting-retention.md](national/it-accounting-retention.md) | the statutory duty to retain accounting and tax records, its period, and its open-ended extension — the standing counterweight to erasure duties |

## What to read for what

| Question | Page |
|---|---|
| lawful basis, minimisation, storage limitation, accountability | `eu/gdpr.md` |
| whether the Regulation applies at all, or a term (personal data, processing, profiling, breach) means what it seems | `eu/gdpr.md` (`gdpr-art-2`, `gdpr-art-4-*`) |
| informing data subjects of data obtained from third parties or scraped from public sources | `eu/gdpr.md` (`gdpr-art-14-5`) + `eu/edpb-guidelines-03-2026.md` |
| transparency duties, access, portability, erasure | `eu/gdpr.md` |
| how fast a data-subject request must be answered; a requester the controller cannot identify | `eu/gdpr.md` (`gdpr-art-12`, `gdpr-art-11`) |
| is pseudonymised or "anonymised" data still personal data? | `eu/gdpr.md` (`gdpr-recital-26`) + `eu/a29wp-opinion-05-2014-anonymisation.md` |
| is a product (software included) a medical device, and does the CRA's sector exclusion reach it? | `eu/mdr.md` + `eu/cra.md` |
| duties on an AI system or general-purpose model, and from when they apply | `eu/ai-act.md` |
| is a data protection impact assessment required, and what must it contain? | `eu/gdpr.md` (`gdpr-art-35-1-3`, `gdpr-art-35-4`, `gdpr-art-36`) + `eu/edpb-wp248-dpia.md` + `case-law/index.md` (`garante-elenco-dpia-2018`) |
| controller vs processor, joint controllership, processor-contract content | `eu/edpb-guidelines-07-2020.md` + `eu/gdpr.md` |
| transferring personal data outside the Union | `eu/eu-us-dpf-adequacy.md` + `eu/scc-2021-914.md` + `eu/gdpr.md` Chapter V |
| cookies, third-party assets, terminal-equipment storage | `eu/eprivacy-directive.md` + `eu/edpb-guidelines-02-2023.md` + `national/it-codice-privacy.md` |
| online payments: strong customer authentication and its exemptions | `eu/psd2.md` + `eu/sca-rts-2018-389.md` |
| a minor's consent to an online service; health, genetic or biometric data under national law | `national/it-codice-privacy.md` + `eu/gdpr.md` |
| breach / incident notification — **separate duties under separate regimes** | `eu/gdpr.md`, `eu/nis2.md`, `eu/cra.md` |
| "does this regime apply to us?" — entity size and sector gates | `eu/eu-scope-definitions.md`, then the instrument's own scope entries |
| product-side security obligations for software placed on the market | `eu/cra.md` |
| ISMS scope, Annex A controls, Statement of Applicability | `international/iso-27001.md` |
| how long must records be kept, and what blocks erasure | `national/it-accounting-retention.md` |
| employee monitoring and remote-control equipment | `national/it-workers-statute.md` + `eu/gdpr.md` (`gdpr-art-88`) |
| whether a court or authority has already decided a point | `case-law/index.md` |

## Standing hazards

Stated in full in `_schema.md`; the short form, because these are the ones that
cost the most:

1. **The amendment trap.** Original text and consolidated text sit under the
   same article number and read identically in tone. An entry must say which one
   it holds.
2. **Same number, different subject.** A directive's article N and its
   transposing act's article N routinely address unrelated matters. Cite the act
   the enforcing authority actually applies.
3. **`in force` ≠ settled.** An instrument can be valid and under appeal at the
   same time. Carry the contest with the citation.
4. **A number is the highest-risk field there is** — deadlines, thresholds, fine
   ceilings. A deadline that is a *formula* must never be recorded as a
   *calendar date*.
5. **Guidance is not law**, and a standard is not a legal basis. Both are citable
   for what they are, neither for more.
