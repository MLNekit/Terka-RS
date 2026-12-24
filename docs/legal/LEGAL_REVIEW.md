# Legal and Source Review: Terka-RS

**Status:** research and engineering audit, not legal advice. This report does **not** approve,
clear or certify any activity, asset use, name or distribution. Consult an IP lawyer before
publishing, registering a trademark or commercial use.

- **Review date / access date for all URLs:** 2026-12-24
- **Project under review:** Terka-RS, an independent clean-room Rust reimplementation of
  Terraria mechanics with a local launcher/asset-extraction tool.
- **Jurisdictions covered:** United States, European Union/EEA (Software Directive), Russian
  Federation; China and Ukraine for trademark-register checks; UK, WIPO and EUIPO via TMview for
  trademark searching. Copyright law of China, Ukraine and the UK was not separately researched.
- **Evidence reviewed:** current repository and git history, launcher/extractor source, CI and
  release workflows, release-archive contents, documentation and the sources cited below.

## 1. Executive summary and risk matrix

| Area | Risk | Finding |
|---|---|---|
| Original assets, music, fonts, binaries, saves or decompiled code in repository/releases | **LOW** (if controls remain in place) | No such files are tracked or found in git history. `.gitignore` excludes extracted assets; CI/release packaging contains only project binaries, licenses and documentation. See §5. |
| Clean-room provenance of project code | **MEDIUM / UNRESOLVED** | No `.cs`, decompiled code or original game binaries found. Specs cite public documentation and asset/data inspection; one historical spec cites a decompiled reference as a source of behaviour facts, and there is no independent provenance audit. Flagged, not deleted; see §5.3. |
| Local copying/decoding/conversion of Steam assets (XNB → PNG/WAV/FX) | **MEDIUM / UNRESOLVED** | Purchasing the game does not by itself settle every reproduction, conversion, extraction or derivative-work question. Valve's contract and copyright law restrict copying/adaptation; local statutory exceptions are narrow and jurisdiction-specific. Local use only; no distribution. See §2.4–2.7. |
| Save-format parsing and `.plr` decryption | **LOW–MEDIUM / UNRESOLVED** | Reads user saves; AES key is a public save-format detail. No Steam/DRM circumvention found in code. Contractual reverse-engineering clauses and local interoperability exceptions still require counsel review. |
| Game mechanics/behaviour reimplementation | **MEDIUM / UNRESOLVED** | Ideas, rules and methods are generally not copyrightable, but expressive code, art, music, text, characters, UI and audiovisual elements are. No patent, trade-dress or full expression-similarity search was performed. |
| Claim that the launcher "verifies license/ownership" | **HIGH → mitigated to LOW before release** | The launcher only checks structural layout markers (app-id file/manifest, `Terraria.exe`, `Content`). It does not verify Steam account entitlement or ownership. Wording was corrected in code and docs. No Steamworks SDK is bundled. |
| Using `Terraria` as project/repository/product name | **HIGH** | Registered US and EU word/figurative marks and documented enforcement. The project has been renamed to Terka-RS; Terraria is used only referentially. See §3.1. |
| Using `TERKA-RS` / `TERKA` as project and repository name | **HIGH / UNRESOLVED** | A live exact `TERKA` registration exists in Nice class 9 in China covering downloadable software/mobile apps/game software; exact `terka` software and game/app uses also exist (PyPI, Google Play, Russian service «Tyorka»). This is a credible conflict in relevant classes. **Publication under Terka-RS is on hold pending IP-counsel/name decision.** See §3.2. |
| GitHub publication and platform enforcement | **MEDIUM–HIGH** | GitHub processes DMCA and separate trademark complaints. Publication requires both a name decision and authenticated repository access. The GitHub repository `MLNekit/Terka-RS` exists (empty, user-owned) but this checkout has no remote and `gh` is not authenticated. See §6. |
| Dependency and bundled-font licenses | **LOW** | Dependency audit shows permissive licenses; OFL/UFL font texts are bundled for launcher fonts. MIT covers only original project code/documentation. See §5.4. |

**Bottom line:** the repository's asset/redistribution controls and the corrected launcher wording
are suitable for a local, non-commercial research build. The **Terka-RS name is not cleared**:
a live exact class-9 `TERKA` mark and third-party software/app uses are a credible conflict. Do
not publish or market under this name until an IP lawyer resolves that risk.

## 2. Copyright, clean-room and local asset use

### 2.1 What is protected, what is not

| Jurisdiction / source | Provision / finding | Limits |
|---|---|---|
| **US** — 17 U.S.C. §§101–102, 106, 107, 117, 1201 (official text: <https://www.copyright.gov/title17/92chap1.html> and <https://www.copyright.gov/title17/92chap12.html>) | §102(a) protects original expression fixed in a tangible medium (literary works, music, pictures, motion pictures/audiovisual works, sound recordings, etc.). §102(b) excludes ideas, procedures, processes, systems, methods of operation, concepts and principles. §106 grants reproduction, derivative-work, distribution, public-performance and display rights. §107 sets the four fair-use factors. §117 permits certain essential-step/archival copies of computer programs. §1201 prohibits circumventing technological measures controlling access. | Fair use is fact-specific and non-commercial status is only one factor, not a safe harbour. §117 is narrow. Case-law application and DMCA safe-harbour details require counsel. |
| **EU/EEA** — Directive 2009/24/EC (official text via legislation.gov.uk mirror: <https://www.legislation.gov.uk/eudr/2009/24/article/1/adopted>, Art. 4/5/6 pages; EUR-Lex CELEX 32009L0024) | Art. 1(1)–(2): computer programs protected as literary works; protection applies to expression, not ideas/principles underlying any element of the program, including interfaces. Art. 4(1): exclusive reproduction (permanent or temporary, in part or whole), translation/adaptation/alteration, distribution. Art. 5(1): acts necessary for use by a lawful acquirer in accordance with intended purpose absent specific contract terms; Art. 5(2) backup; Art. 5(3) observation/study/testing while loading/running. Art. 6: decompilation for interoperability only by a licensee/rightful user, only if information is not readily available, confined to necessary parts, not used for other goals, not shared except for interoperability, and not used to make a substantially similar program. Art. 8(2) (<https://www.legislation.gov.uk/eudr/2009/24/article/8/adopted>): contractual terms contrary to Art. 6 and Art. 5(2)/(3) are null and void. | Directive is implemented nationally and covers computer programs; separate copyright rules apply to artworks/music/fonts/audiovisual assets (InfoSoc Directive 2001/29/EC was not separately researched here). Art. 5/6 do not authorize copying game art/music or building a substantially similar expression. |
| **Russia** — Civil Code Part IV, Arts. 1259, 1270, 1280 (official/consultant texts: <https://www.consultant.ru/document/cons_doc_LAW_64629/be05678dc42ddc67aae5be9ba9beebd367fb9a3f/>, <https://www.consultant.ru/document/cons_doc_LAW_64629/dffcf0b87b80ff38f430dc822a0074e76ccd41a0/>, <https://www.consultant.ru/document/cons_doc_LAW_64629/3cbc9e0590122df6ade6baf1d39f9ee34411c24a/>) | Art. 1259: literary/artistic works, programs for computers protected as literary works; ideas, concepts, principles, methods, processes, systems and ways of solving problems are not protected; Art. 1259(7) titles/characters can be protected where independently creative. Art. 1270(2): reproduction includes recording in computer memory; use is regulated regardless of profit-making purpose; includes distribution, translation/processing and making available. Art. 1280: a person lawfully possessing a copy may perform acts necessary for functioning, make an archival copy, study/test the program, and decompile for interoperability only under strict conditions (information not previously available, only necessary parts, only for interoperability, not shared, not used to develop a substantially similar program) and may not conflict with normal use or unreasonably prejudice the rightsholder. | English paraphrase only; Russian case-law interpretation and whether game assets are treated as part of a computer program or separate works need local counsel. Art. 1270(2) expressly does not depend on profit motive, so "non-commercial" is not a blanket exception. |

**Application to Terka-RS:** game rules, numeric mechanics and format facts are the least
protected layer. Code is protected as expression, and art, music, sound, text/dialogue, character
names/likeness, UI layout and audiovisual combinations can be protected separately. Reproducing
a complete game's expressive content—even with newly written Rust code—is not automatically
lawful merely because it is clean-room. Non-commercial fan-game statements by Re-Logic staff are
not a formal licence (see §2.6).

### 2.2 Clean-room, interoperability, observation and decompilation

- **US:** no general statutory reverse-engineering exception exists for copyright; case law has
  applied fair use to some interoperability reverse engineering, but the four §107 factors are
  fact-specific. §1201 separately restricts circumventing access controls. The project's code
  contains no DRM circumvention or Steam-client modification.
- **EU:** Art. 5(3) permits observing/studying/testing while performing licensed acts; Art. 6
  permits limited decompilation to obtain interoperability information, not to copy assets or
  create a substantially similar program. Art. 6 information cannot be shared or reused for
  another goal.
- **Russia:** Art. 1280(2)–(4) similarly permits study/test and limited decompilation for
  interoperability, with the express bar on using it to develop a substantially similar program
  and the normal-use/prejudice proviso.
- **Terka-RS status:** the repository has a documented clean-room workflow (`docs/CLEANROOM.md`,
  `docs/specs/`, `docs/reference/`) and no original `.cs`/decompiled files. However, one
  historical spec (`docs/specs/npc_sprites.md`, line 160) names a "decompiled 1.4.6.2 reference
  (behavior facts only, no code)" as a source. That does not show copied code, but it weakens the
  claim that no researcher ever consulted decompiled code. It is flagged for review and **was not
  deleted**. The policy in `docs/LEGAL.md`/`docs/CLEANROOM.md` was updated to prohibit using
  decompiled assemblies as a code source.

### 2.3 Steam Subscriber Agreement and Re-Logic terms

- **Valve Steam Subscriber Agreement (SSA)**, last updated **10 September 2026**, accessed
  2026-12-24: <https://store.steampowered.com/subscriber_agreement/>.
  - §2.A: Valve grants a non-exclusive licence to use Content and Services for **personal,
    non-commercial use**; Content is **licensed, not sold**; no title/ownership passes.
  - §2.F: all title, ownership and IP rights in Content and Services remain with Valve and/or its
    licensors.
  - §2.G: users may not copy, reproduce, publish, distribute, translate, reverse engineer, derive
    source code from, modify, disassemble, decompile or create derivative works from Content and
    Services, or remove proprietary notices, **except as permitted by the agreement, Subscription
    Terms/Rules of Use, or applicable law**. Commercial exploitation is separately restricted.
  - **Limit:** this is a contract between the user and Valve. It does not grant any rights from
    Re-Logic, does not authorize redistribution, and does not settle whether a local
    extraction/conversion is permitted by mandatory-law exceptions. For EU/UK subscribers the
    SSA is governed by habitual-residence law; elsewhere Washington law applies.
- **tModLoader Terms of Service**, last updated 27 March 2020, accessed 2026-12-24:
  <https://store.steampowered.com/eula/1281930_eula_0>.
  - States the Terraria game and **Terraria® trademark** are owned by Re-Logic, Inc.
  - Permits the Terraria trademark only in a referential phrase such as "for use with" or
    "compatible with"; **the Terraria name may not be part of the mod/product name**, must be
    less prominent than the product name, must not imply endorsement/sponsorship/association, and
    must not present Re-Logic in a false or derogatory light.
- **Re-Logic website terms** at <https://re-logic.com/legal> and <https://terraria.org/terms>
  are website terms of use (personal, non-commercial, no copying/mirroring of site materials);
  the pages did not render substantive text through the automated fetch. The Steam EULA endpoint
  for app 105600 (`https://store.steampowered.com/eula/105600_eula_0`) returned an error in this
  environment. **No separate public Re-Logic game EULA or open-source licence was obtained**;
  this is a research limit and an open question for counsel.
- **Re-Logic staff statement on fan games** (Loki, identified as Head of Business Strategy on
  <https://re-logic.com/team>), official forum thread accessed 2026-12-24:
  <https://forums.terraria.org/index.php?threads/what-is-re-logics-stance-on-any-and-all-fan-games.145590/>.
  The post says that, absent a pre-existing legal agreement, "any game/fan game/whatever that
  utilizes Terraria IP in any way is a potentially-infringing work" and that Re-Logic will defend
  its IP. This is a public staff statement, not a licence or legal opinion, and informal forum
  comments are not a substitute for permission.
- **GitHub DMCA notices filed by Re-Logic** (2023 and 2024) targeted repositories containing
  decompiled Terraria source and state that Re-Logic holds copyrights and trademarks:
  <https://github.com/github/dmca/blob/master/2023/03/2023-03-13-terraria.md> and
  <https://github.com/github/dmca/blob/master/2024/08/2024-08-14-terraria.md>.

**Distinction:** Valve's SSA governs the user's Steam access and use of downloaded Content;
Re-Logic owns Terraria's copyrights/trademark and its own terms/stance govern the game IP. A
Steam purchase does not transfer ownership or grant redistribution rights, and nothing in the
SSA grants permission to publish derivative assets or code.

### 2.4 Local extraction/conversion: act-by-act assessment

| Act | Assessment | Risk |
|---|---|---|
| Download/install Terraria via Steam and run it | Authorised personal use under Steam SSA §2.A, subject to SSA restrictions and Re-Logic rights | LOW (for normal Steam use) |
| Read XNB files and decode textures/sounds/fonts into memory to run a compatible engine | Reproduction/loading is within Art. 4(1)(a) EU and must rely on Art. 5(1) (lawful acquirer, intended purpose) or equivalent; US §117/fair use and Russian Art. 1280(1) are narrow and fact-specific | MEDIUM / UNRESOLVED |
| Persistently extract/convert all assets to PNG/WAV/FX and copy XACT banks in an `extracted/` folder | Creates additional copies/format conversions/derived files. No clear statutory exception covers making a standalone asset library; SSA §2.G restricts copying, translating, modifying and derivative works except as allowed by law. Purchase alone is not permission | MEDIUM / UNRESOLVED; **local only, never distribute** |
| Commit, upload, publish in a release, or share extracted assets | Unauthorised reproduction/distribution and derivative work in all three jurisdictions; would trigger DMCA/trademark enforcement risk | HIGH (prohibited; controls verified) |
| Parse `.wld`/`.map`/`.plr` and decrypt `.plr` with the public format key | Interoperability parsing of the user's own saves; `.plr` AES key is a save-format detail, not a Steam DRM bypass. Still subject to SSA reverse-engineering clause and local-law limits | LOW–MEDIUM / UNRESOLVED |
| Include original game binaries, DLLs, fonts, music, sprites, text or decompiled code | Direct reproduction/distribution; not present in the repository or history | HIGH if added (currently absent) |

**Non-commercial use is not automatically lawful:** US fair use weighs purpose but is not decided
by non-commercial status alone; Russian Art. 1270(2) applies regardless of profit; EU exceptions
are specific and narrow; and Re-Logic's statement treats unauthorised fan games as potentially
infringing regardless of price.

## 3. Trademark research

### 3.1 Re-Logic / TERRARIA

| Fact | Source | Access date | Jurisdiction / scope | Limits |
|---|---|---|---|---|
| US word mark **TERRARIA**, Reg. No. 4,176,854, classes 9 and 41, filed 12 May 2011, registered 17 July 2012, status registered and renewed | USPTO TTABVUE docket <https://ttabvue.uspto.gov/ttabvue/v?pno=92087510&pty=CAN>; see also <https://www.trademarkia.com/owners/relogic-inc> | 2026-12-24 | United States | Docket/Trademarkia aggregation; verify current TSDR status with USPTO. |
| US figurative **TERRARIA**, Reg. No. 4,180,576, classes 9 and 41, filed 12 May 2011, registered 24 July 2012, status Section 8 & 15 accepted | <https://trademarks.justia.com/853/19/terraria-85319634.html>; TTABVUE docket above | 2026-12-24 | United States | Secondary database; verify TSDR. |
| EU word mark **TERRARIA** CTM 013460316 and figurative mark CTM 013460431, registered 4 May 2015, classes 9, 14, 16, 18, 25, 26, 28, 41 | WIPO/ADR decision reproducing EUIPO data: <https://eu.adr.eu/decisions/detail?id=638887f9ef60f331be040302> | 2026-12-24 | European Union | Aggregated citation; verify EUIPO eSearch plus current status. |
| Additional US registrations/applications exist (e.g. Reg. 5,206,169; 5,219,654; 6,032,904; 7,523,543 for toys; application 98829406) | TTABVUE search <https://ttabvue.uspto.gov/ttabvue/v?pnam=Re-Logic%2C%20Inc.>; Trademarkia owner page | 2026-12-24 | United States | Not exhaustive; statuses vary. |
| Re-Logic has active TTAB proceedings: Opposition 91296087 (filed 2025-01-01, terminated 2025-10-23) and Cancellation 92087510 (filed 2025-02-10, terminated 2025-07-10) | <https://ttabvue.uspto.gov/ttabvue/v?pno=91296087&pty=OPP> and <https://ttabvue.uspto.gov/ttabvue/v?pno=92087510&pty=CAN> | 2026-12-24 | United States | Merely shows active enforcement; outcomes/details not analysed. |
| tModLoader ToS restricts Terraria mark to referential "compatible with/for use with" use and bars it from product/mod names | <https://store.steampowered.com/eula/1281930_eula_0> | 2026-12-24 (last updated 2020-03-27) | Contractual/Steam product policy, not a global trademark statute | Applies to tModLoader users; reflects Re-Logic's brand position, not a statutory test. |
| GitHub DMCA notices 2023/2024 for decompiled Terraria source | GitHub `github/dmca` links in §2.3 | 2026-12-24 | Platform enforcement | Copyright notices, not trademark decisions. |

**Conclusion:** using `Terraria` in the project name/repository/executable/domain is high risk.
The current project uses `Terka-RS` and restricts `Terraria` to descriptive compatibility
references with a non-affiliation disclaimer. Referential use is still a fact-specific
nominative-fair-use argument, not a guarantee; do not use logos, official fonts/art or imply
endorsement.

### 3.2 TERKA / TERKA-RS / TYORKA

**Method:** official EUIPO/TMDN **TMview** JSON API (session cookie primed at
<https://www.tmdn.org/tmview/>) was queried on 2026-12-24 with `basicSearch=terka` across all
offices (863 results, 9 pages of 100) and with Cyrillic/related checks. Exact records were
inspected through TMview detail XML (`https://www.tmdn.org/tmview/api/trademark/data/<ST13>`).
Direct EUIPO eSearch plus, WIPO Global Brand Database, USPTO TSDR, UKIPO search and Ukrainian SIS
were not fully queryable in this environment (TMview aggregates EUIPO/WIPO/USPTO/UKIPO/UANIPIO
data; see limits). Russian FIPS record page was reachable but text extraction was unreliable;
Rospatent/TMview status is used where noted. **This is a preliminary, not exhaustive clearance
search; device marks, phonetic equivalents and unregistered rights require counsel.**

| Mark / record | Office / register | Classes | Status / dates | Owner / notes | Relevance |
|---|---|---|---|---|---|
| **TERKA**, reg. 61865118 (`CN500006186511809`), app. 61865118 | China (CNIPA data via TMview) | **9** | **Registered**; filed 2021-12-31, registered 2022-09-07, expires 2032-09-06 | Shanghai Pidong Culture Media Co., Ltd. (English translation of the Chinese record name) | **Direct conflict in class 9**: goods include downloadable computer software, downloadable mobile applications, downloadable computer applications and **downloadable computer game software**. |
| **TERKA**, reg. 61865170 (`CN500006186517035`) | China via TMview | 35 | Registered; same dates | Same owner | Advertising/business services; adjacent class. |
| **TERKA**, reg. 61858282 (`CN500006185828216`) | China via TMview | 16 | Registered; 2022-09-14 to 2032-09-13 | Same owner | Paper/printed matter; not core software. |
| **TERKA**, reg. 244266 (`CZ500000000166736`) | Czech Republic via TMview | 9, 16, 25, 28, 35, 41 | **Expired 2011-04-23** | MARSHALL CAVENDISH ČR, s.r.o. | Expired, no live conflict; historical exact mark in classes 9/41. |
| **terka**, reg. 30008922 (`DE500000300089228`) | Germany via TMview | 9, 35, 37, 41, 42 | **Registration cancelled 2010-03-01** | Kamm, Thomas Friedrich | Cancelled, not a live conflict; historical exact mark in software/IT classes. |
| **TYORKA**, reg. 330141 (`RU500000000330141`) | Russia via TMview; FIPS record page `https://www1.fips.ru/registers-doc-view/fips_servlet?DB=RUTM&DocNumber=330141` reachable | 16, 25, 35, 41, 42, 43 | **Ended** (TMview; filed 2006-04-05, registered 2007-07-24) | NP O.G.I.-PRODUKT | Historical exact Cyrillic mark in classes 41/42; not active per TMview. |
| **terka**, reg. 288637 (`UA50000M201901203`), **terka**, reg. 288638 (`UA50000M201901205`), **terka**, reg. 362046 (`UA50000M202318507`) | Ukraine (UANIPIO data via TMview) | **35** (all) | **Registered**; 288637/288638 filed 2019-01-21, registered 2020-12-28, expire 2029-01-21; 362046 filed 2023-10-05, registered 2025-04-16, expires 2033-10-05 | Oleksandr Viktorovych Miroshnychenko and Karina Viktorivna Omelianenko | Live exact marks, but only class 35 (advertising/business services), not classes 9/41/42. Prior WHOIS report (certificate 288638, class 35, Miroshnichenko) is broadly confirmed, but official record also lists a second owner and two additional marks. Direct SIS (`sis.nipo.gov.ua`) was unreachable (connection status 000). |
| Exact `terka`/`TERKA` in EUIPO (EM), UK (GB), WIPO (WO), US (US) | TMview query across 863 records, exact-name filter (`TERKA`/`TYORKA`); no live exact records in classes 9/41/42 found for EM/GB/WO/US | — | — | — | Not a clearance: TMview data may lag; device marks and similar phonetics were not exhaustively searched; direct registers were not all accessible. Similar live marks exist (e.g. `TERKANE` FR classes 35/39/41/42; `STERKA` SE classes 9/35/36/41/45; `WATERPARK TERKAPLE` etc.), requiring similarity analysis. |

**Third-party uses verified outside trademark registers:**

| Use | Primary source | Access date | Relevance / limits |
|---|---|---|---|
| PyPI package **`terka`** v3.0.1, "CLI utility for creating and managing tasks in a terminal", 136 releases; earliest upload 2023-01-21, latest 2026-04-07; author Andrei Markin | <https://pypi.org/pypi/terka/json> | 2026-12-24 | Exact name in software distribution; not proof of trademark registration, but prior software use and potential source confusion in class 9 software. |
| Google Play app **`Terka - Trivia Harian`**, package `com.khifrandev.terka`, developer Khifrandev Solution, updated 2026-08-04; trivia game app (150+ questions), contains ads | <https://play.google.com/store/apps/details?id=com.khifrandev.terka> | 2026-12-24 | Exact name for a game app; evidence of third-party use in games/apps; not a trademark registration record; country of first use not established. |
| Russian service **«Tyorka»** at <https://terka.io>/<https://new.terka.io> (city events/affinity service and mobile app «Tyorka»); operator OOO Bitbarrel Media (OGRN 1243900007966, INN 3900027811) | <https://new.terka.io/terms>, <https://new.terka.io/privacy> | 2026-12-24 | Exact Cyrillic equivalent/pronunciation (`Tyorka` ≈ "tyorka"; PyPI itself notes the pronunciation). Use in events/app services (possible classes 41/42/9); no active exact Russian registration was found in TMview (record 330141 is Ended); registration search limits apply. |
| Domain `terka.ua` / certificate 288638 | WHOIS aggregator DIG.UA <https://dig.ua/en/search/terka.ua/about>; Ukrainian record cross-checked via TMview | 2026-12-24 | WHOIS is secondary; TMview/UANIPIO data lists certificate 288638 class 35 owned by Miroshnichenko and Omelianenko. Domain itself is not a trademark clearance. |

**Trademark conclusion:** `TERKA-RS` is **not cleared**. An exact, live `TERKA` registration in
Nice class 9 in China covers downloadable software/mobile apps/game software, and exact `terka`
uses exist in software and game/app markets. The earlier Czech/German exact registrations are
expired/cancelled and the Russian `TYORKA` record is ended, but those facts do not eliminate the
Chinese class-9 mark, the Ukrainian class-35 family, or unregistered third-party uses. Risk is
**HIGH / UNRESOLVED**. In line with the audit instruction, no GitHub publication under this name
was performed and no alternative name was silently selected.

## 4. GitHub policies

- **GitHub DMCA Takedown Policy** — <https://docs.github.com/en/site-policy/content-removal-policies/dmca-takedown-policy>, accessed 2026-12-24. GitHub provides notice-and-takedown and counter-notice procedures for copyright complaints and invokes DMCA safe-harbour procedures. Its policy states the DMCA process is only for copyright complaints, not trademark complaints. Takedowns can disable repositories; counter-notices have legal consequences.
- **GitHub Trademark Policy** — <https://docs.github.com/en/site-policy/content-removal-policies/github-trademark-policy>, accessed 2026-12-24. Using a company/business name or mark in a way that may mislead or confuse about affiliation may violate the policy; use unrelated to the trademarked goods/services is not necessarily a violation; usernames are first-come, first-served; GitHub may suspend accounts for clear intent to mislead or give an opportunity to clear up confusion. Registered-trademark reports require registration number/office and a good-faith statement.
- **Repository state:** the existing GitHub repository `MLNekit/Terka-RS` (owner `MLNekit`, public, empty, default branch `main`, description "Unofficial community Rust reimplementation of Terraria.", created 2026-12-24T07:49:48Z) was verified via the public GitHub API (`https://api.github.com/repos/MLNekit/Terka-RS`); `https://api.github.com/repos/MLNekit/terka-rs` resolves to it, so the `terka-rs` slug is already associated with that user-owned repository. **Limit:** public metadata does not prove local permission to push; this checkout has no git remote, `gh auth status` reports not logged in, and no credentials were inspected.

## 5. Implementation audit

### 5.1 Verified technical facts

- **Tracked files / history:** no `.png`, `.xnb`, `.xwb`, `.xsb`, `.xgs`, `.wav`, `.mp3`, `.ogg`, `.wld`, `.plr`, `.exe`, `.dll`, `.cs`, `.csproj` or `.sln` files are tracked or present in git history (`git ls-files`, `git log --all --name-only`). Current tracked file count and hygiene check are recorded in the final report/LEDGER.
- **Launcher detection is structural:** `terka-assets::TerrariaInstall::open` checks `Terraria.exe`, `Content`, and either `steam_appid.txt` = 105600 or an `appmanifest_105600.acf` marker; the launcher checks manifest `appid` text, `Content/Images/NPC_1.xnb` and `Content/Sounds`. It does **not** contact Steam, call Steamworks, inspect account ownership or verify entitlement. Strings saying "license verified/OK" and "Verify license" were removed; the launcher/tools now report **"installation detected; ownership not independently verified"**.
- **Extraction is local:** `terka-launcher` decodes `Content` files into a user-selected output directory (default `./extracted`, ignored by `.gitignore`) and writes `extraction-manifest.json` with counts/paths, not asset bytes. There is no upload, telemetry or network code in the launcher. Release workflow packages only project `.exe` files, license/notice files, docs and font license texts.
- **CI/release:** CI runs hygiene, fmt, clippy, tests and a release build; it does not extract game assets, cache `extracted/`, or upload assets. Release workflow builds executables and packages only the documentation/license files listed in `.github/workflows/release.yml`. Local `dist/` is ignored and was produced only for local verification; its archive must be re-checked after changes.
- **DRM / Steam behavior:** no Steamworks SDK, Steam emulation, license bypass, executable patching, memory injection or DRM circumvention code found. `.plr` AES decryption uses the documented public save-format key and operates only on user-supplied saves; it is not a Steam DRM circumvention, though the contractual reverse-engineering question remains (see §2.3–2.4).
- **Dependencies:** dependency audit over 350 packages found permissive licenses; `r-efi` and `self_cell` are dual-licensed and used under MIT/Apache-2.0. `epaint_default_fonts` (OFL/UFL/MIT texts) is bundled with the launcher; license texts are in `licenses/fonts/` and `THIRD_PARTY_NOTICES.md`. MIT `LICENSE` now explicitly states it covers only original project code/documentation, not Terraria or third-party assets/trademarks.
- **Documentation corrections:** `README.md`, `docs/LAUNCHER.md`, `docs/LEGAL.md`, `docs/RELEASE.md`, `docs/RELEASE_NOTES_TEMPLATE.md`, `docs/GOAL.md`, `TRADEMARK.md`, `THIRD_PARTY_NOTICES.md`, `CHANGELOG.md`, launcher UI and tools output were updated to remove ownership/license-verification claims and add disclaimers.

### 5.2 Clean-room provenance findings (flagged, not deleted)

- No original C# source, decompiled assemblies, game binaries or copied asset files were found in the working tree or git history.
- The repository contains specifications and tables derived from public wiki descriptions and read-only inspection of installed assets (NPC names, numeric stats, IDs, texture dimensions, frame counts, game constants). These may include factual data and short names; some could be argued to be original expression or character/title material depending on use. No long original dialogue/text corpus was identified in the audit, but a full expression-similarity review was not performed.
- One spec explicitly cites a decompiled 1.4.6.2 reference as a behaviour source: `docs/specs/npc_sprites.md:160`. The spec says "behavior facts only, no code"; no code fragments were found. This is a provenance flag requiring human review/possibly re-derivation from public sources/assets; it was not deleted.
- The clean-room separation is procedural/self-reported; there is no independent provenance log or third-party audit. Treat clean-room status as **UNRESOLVED, low-to-medium residual risk**, not a legal conclusion.

### 5.3 User responsibilities and assumptions

- Users must own a valid Terraria licence. The software cannot and does not verify that; passing structural checks is not evidence of ownership.
- Users must keep `extracted/`, saves and other original game data local; maintainers must never commit, upload, attach or release them.
- Local extraction/conversion may create copies/adaptations; the legality of doing so for personal interoperability is unsettled and jurisdiction-specific. If counsel advises otherwise, the extraction feature may need to be disabled or limited.

## 6. Open questions for an IP lawyer

1. Is a clean-room Rust reimplementation of Terraria mechanics, using user-owned assets at runtime, permissible in the target jurisdictions, and what specific expressive elements (art, audio, text, UI, character names, data tables) must be avoided or licensed?
2. Does local XNB→PNG/WAV/FX extraction/conversion fall within any statutory exception (US §117/fair use, EU Art. 5/6 Software Directive, Russian Art. 1280), or does it require Re-Logic permission? Does Steam SSA §2.G change that analysis?
3. Is `.plr` decryption/format parsing permitted interoperability, and is the public AES key a technological protection measure under §1201 or equivalent law?
4. Can the project use `Terka-RS` / `terka-rs` / `Tyorka`-adjacent branding given the live Chinese class-9 `TERKA` registration, Ukrainian class-35 marks, PyPI `terka`, Google Play `Terka - Trivia Harian`, and the Russian «Tyorka» service? Should the name be abandoned or licensed/cleared?
5. What is the current status of all TERRARIA registrations (US TSDR, EUIPO, UKIPO, WIPO, Russian Rospatent) and Re-Logic's fan-game/licence position? Would a written permission or licence be required?
6. Are there design patents, trade dress, database/compilation rights, font/typeface rights or moral-rights issues in the UI, data tables, sounds, or extracted content not covered by this review?
7. What provenance documentation is needed for specs derived from decompiled references or observed asset data, and should `docs/specs/npc_sprites.md` be re-derived/rewritten to rely only on public sources and asset measurements?

## 7. Sources and access record

All URLs accessed **2026-12-24**. Primary/official sources were used where accessible; secondary
databases are marked as such.

- US Copyright Office, Title 17 Chapter 1: <https://www.copyright.gov/title17/92chap1.html>; Chapter 12: <https://www.copyright.gov/title17/92chap12.html>.
- Directive 2009/24/EC: EUR-Lex CELEX 32009L0024; article texts via <https://www.legislation.gov.uk/eudr/2009/24/article/1/adopted>, `.../article/4/adopted`, `.../article/5/adopted`, `.../article/6/adopted`, `.../article/8/adopted`; WIPO Lex full text (Spanish) confirms Art. 8(2) contract-override rule (EUR-Lex English HTML fetch returned no body in this environment).
- Russian Civil Code Arts. 1259, 1270, 1280: <https://www.consultant.ru/document/cons_doc_LAW_64629/be05678dc42ddc67aae5be9ba9beebd367fb9a3f/>, <https://www.consultant.ru/document/cons_doc_LAW_64629/dffcf0b87b80ff38f430dc822a0074e76ccd41a0/>, <https://www.consultant.ru/document/cons_doc_LAW_64629/3cbc9e0590122df6ade6baf1d39f9ee34411c24a/>.
- Steam Subscriber Agreement (last updated 2026-09-10): <https://store.steampowered.com/subscriber_agreement/>.
- tModLoader Terms of Service (last updated 2020-03-27): <https://store.steampowered.com/eula/1281930_eula_0>.
- Re-Logic: <https://re-logic.com/legal>, <https://re-logic.com/team>, <https://terraria.org/terms>; fan-game forum thread: <https://forums.terraria.org/index.php?threads/what-is-re-logics-stance-on-any-and-all-fan-games.145590/>.
- GitHub DMCA policy: <https://docs.github.com/en/site-policy/content-removal-policies/dmca-takedown-policy>; GitHub Trademark Policy: <https://docs.github.com/en/site-policy/content-removal-policies/github-trademark-policy>; Re-Logic DMCA notices: <https://github.com/github/dmca/blob/master/2023/03/2023-03-13-terraria.md>, <https://github.com/github/dmca/blob/master/2024/08/2024-08-14-terraria.md>.
- Re-Logic TERRARIA records: <https://ttabvue.uspto.gov/ttabvue/v?pno=92087510&pty=CAN>, <https://ttabvue.uspto.gov/ttabvue/v?pno=91296087&pty=OPP>, <https://ttabvue.uspto.gov/ttabvue/v?pnam=Re-Logic%2C%20Inc.>, <https://trademarks.justia.com/853/19/terraria-85319634.html>, <https://www.trademarkia.com/owners/relogic-inc>, <https://eu.adr.eu/decisions/detail?id=638887f9ef60f331be040302>.
- TMview/TMDN (EUIPO): <https://www.tmdn.org/tmview/>; query API `https://www.tmdn.org/tmview/api/search/results`; detail API `https://www.tmdn.org/tmview/api/trademark/data/<ST13>`; key records `CN500006186511809`, `CN500006186517035`, `CN500006185828216`, `CZ500000000166736`, `DE500000300089228`, `RU500000000330141`, `UA50000M201901203`, `UA50000M201901205`, `UA50000M202318507`.
- Rospatent/FIPS record 330141: <https://www1.fips.ru/registers-doc-view/fips_servlet?DB=RUTM&DocNumber=330141>.
- PyPI `terka`: <https://pypi.org/pypi/terka/json>; Google Play `Terka - Trivia Harian`: <https://play.google.com/store/apps/details?id=com.khifrandev.terka>; Russian «Tyorka»: <https://new.terka.io/terms>, <https://new.terka.io/privacy>, <https://terka.io/>; `terka.ua` WHOIS aggregator: <https://dig.ua/en/search/terka.ua/about>.
- GitHub API: <https://api.github.com/repos/MLNekit/Terka-RS>, <https://api.github.com/users/MLNekit/repos>.

**Search limits:** TMview data is an official EUIPO/TMDN aggregation but may lag national
registers; direct EUIPO eSearch plus, WIPO Global Brand Database, USPTO TSDR/TESS, UKIPO and
Ukrainian SIS searches were not all accessible or exhaustive. Device marks, transliterations,
phonetic similarity and common-law use were not fully searched. No conclusion of "cleared",
"approved", "safe" or "legal" is made or implied.
