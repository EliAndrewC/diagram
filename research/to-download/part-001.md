# Sources to download - the working list

**This is the canonical list, kept in the diagram repository (feature 313).** Your file in `academic-sources/` is a copy of
it. Mark the copy as you go; nothing else in it needs editing.

**Marking an entry.** Under each heading are three lines. Turn `[ ]` into `[x]` for what happened:

- **downloaded** - you have the whole work, saved in `academic-sources/`.
- **partial** - you have only part of it, such as the abstract or an excerpt.
- **paywalled** - it needs a paid or institutional login. It can be ticked with partial, when the abstract was free.
- **not found** - you could not find it anywhere. Tick it alone.
- **Found elsewhere** - tick it with downloaded or partial when what you have came from somewhere other than the links
  given, and write where after `where:`.
- **Saved as** is optional: the file's name, if you want to save the session matching your download to its entry.

**When you are ready, say "ingest".** The session records your marks here, archives the files you saved, and tells you
about anything it could not settle. **Say "sync"** to have your copy replaced by this list, with the entries added since
your last sync. Sync refuses while your copy holds marks that have not been ingested, so nothing you mark is lost.

New entries are only ever added at the very end of the file, never in between, so once you have worked to the end of a
part, that part stays done.

---

<!-- high-risk: imported from specs/312-uncited-source-catalog/high-risk-sources.md -->
## High-risk sources: download before feature 312 can close

The GM, 2026-10-02 (verbatim in `request.md`): a cited source the archive cannot fetch now may never have been read, so
what the record says it says is at unusually high risk of being wrong. These come FIRST, ahead of the regular
`/host-l7r-repo/academic-sources/TO-DOWNLOAD.md`. Feature 312 is not complete until the GM has downloaded each one (into
`academic-sources/`, which `make archive-inbox` archives) or reported it cannot be found, and a `source-reader` and
`quote-check` have confirmed that each says what the record says it says.

How the list was made (observed 2026-10-02): the cited URLs archived `partial` with under 200 characters of text, captured
again one at a time with `make archive URL=`; these still refused. Their keys from the manifest rows; what rests on each
from a grep of its key over `research/questions/*.notes.html`; how it was read from the HTML comments in its registry entry.

## Tier 1 - a footnote rests on it (7)

Each was recorded as read by an earlier session or a `source-reader`, by a route other than a plain fetch; verify that it
says what the footnotes quote.

### H1. [diagram] Tokyo Museum Collection (ToMuCo), "炭俵" (charcoal bale), Edo-Tokyo Museum accession 90007940 (`edo-tokyo-sumidawara`)

- Mark: [x] downloaded | [ ] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](https://museumcollection.tokyo/works/6531424/)**
- Fallback: [Google: Tokyo Museum Collection (ToMuCo), "炭俵" (charcoal bale), Edo-Tokyo Museum accessi](https://www.google.com/search?q=Tokyo%20Museum%20Collection%20%28ToMuCo%29%2C%20%22%E7%82%AD%E4%BF%B5%22%20%28charcoal%20bale%29%2C%20Edo-Tokyo%20Museum%20accession%2090007940)
- **Rests on it:** "How our maps draw straw bales of rice and charcoal (tawara)" (`research/questions/0199-straw-bales-of-rice-and-charcoal-tawara.drawing.html`); "Straw bales of rice and charcoal (tawara)" (`research/questions/0199-straw-bales-of-rice-and-charcoal-tawara.html`).
- **How it was read before (the entry's own notes):** READ 2026-09-27 through WebFetch by a source-reader (feature 267); the host refuses the container's own fetch (403)
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 403 (feature 309).

### H2. [diagram] IRRI Rice Knowledge Bank, sun drying and drying-floor area (`irri-drying-floor`)

- Mark: [x] downloaded | [ ] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](http://web.archive.org/web/20230624043456/http://www.knowledgebank.irri.org/grainQuality/module_4/popups/pu_drying.htm)**
- Fallback: [Google: IRRI Rice Knowledge Bank, sun drying and drying-floor area](https://www.google.com/search?q=IRRI%20Rice%20Knowledge%20Bank%2C%20sun%20drying%20and%20drying-floor%20area)
- **Rests on it:** "How our maps draw threshing and drying yards (niwa)" (`research/questions/0037-threshing-and-drying-yards-at-farmhouses-niwa.drawing.html`); "Threshing and drying yards at farmhouses (niwa)" (`research/questions/0037-threshing-and-drying-yards-at-farmhouses-niwa.html`).
- **How it was read before (the entry's own notes):** READ 2026-09-06 at http://web.archive.org/web/20230624043456/http://www.knowledgebank.irri.org/grainQuality/module_4/popups/pu_drying.htm (feature 195) | READ 2026-08-28
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 429 (feature 309).

### H3. [diagram] Storozum et al., "Geoarchaeological evidence of the AD 1642 Yellow River flood that destroyed Kaifeng", Scientific Reports 2020 (PMC 7048742) (`kaifeng-pmc7048742`)

- Mark: [x] downloaded | [ ] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC7048742/)**
- Fallback: [Google: Storozum et al., "Geoarchaeological evidence of the AD 1642 Yellow River flood t](https://www.google.com/search?q=Storozum%20et%20al.%2C%20%22Geoarchaeological%20evidence%20of%20the%20AD%201642%20Yellow%20River%20flood%20that%20destroyed%20Kaifeng%22%2C%20Scientific%20Repor)
- **Rests on it:** "Cities on rivers" (`research/questions/0175-cities-on-rivers.html`).
- **How it was read before (the entry's own notes):** READ 2026-09-06 at https://www.ncbi.nlm.nih.gov/pmc/articles/PMC7048742/ (feature 195) | READ 2026-08-28
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 403 (feature 309).

### H4. [diagram] L5R Wiki (Fandom), "Seidō" (`l5r-fandom-seido`)

- Mark: [x] downloaded | [ ] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](https://l5r.fandom.com/wiki/Seid%C5%8D)**
- Fallback: [Google: L5R Wiki (Fandom), "Seidō"](https://www.google.com/search?q=L5R%20Wiki%20%28Fandom%29%2C%20%22Seid%C5%8D%22)
- **Rests on it:** "How our maps draw a village shrine's monk, the monk's dwelling (kuri), its records and its land" (`research/questions/0221-the-country-monk-who-keeps-a-village-shrine-and-their-dwelling-kuri.drawing.html`).
- **How it was read before (the entry's own notes):** READ 2026-09-27 by a source-reader (feature 272), from the page's wikitext as the site's public MediaWiki API returns it, fetched with curl; the page itself refuses automated fetches (403) and opens in a browser
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 403 (feature 309).

### H5. [diagram] "Drought characteristics and their impact on vegetation net primary productivity in the climate-sensitive transition zone", PLOS ONE (2026), doi 10.1371/journal.pone.0343746 (`plos-transition-zone-drought`)

- Mark: [x] downloaded | [ ] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](https://pmc.ncbi.nlm.nih.gov/articles/PMC12935246/)**
- Fallback: [Google: "Drought characteristics and their impact on vegetation net primary productivity](https://www.google.com/search?q=%22Drought%20characteristics%20and%20their%20impact%20on%20vegetation%20net%20primary%20productivity%20in%20the%20climate-sensitive%20transition%20zon)
- **Rests on it:** "How our maps place and draw wells (ido)" (`research/questions/0196-communal-wells-ido.drawing.html`); "Communal wells (ido)" (`research/questions/0196-communal-wells-ido.html`).
- **How it was read before (the entry's own notes):** READ 2026-09-12 in full through PubMed Central; open access
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 403 (feature 309).

### H6. [diagram] Kojima Nobuyasu, 「How the acting superintendent of Sensoji was appointed in the late early-modern period」 (translated; original: 「近世後期における浅草寺別当代の就任過程」), Soka University institutional repository (`kojima-sensoji-bettodai`)

- Mark: [x] downloaded | [ ] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](https://soka.repo.nii.ac.jp/record/35917/files/sokahogaku28_1_2.pdf)**
- Fallback: [Google: Kojima Nobuyasu, 「How the acting superintendent of Sensoji was appointed in the ](https://www.google.com/search?q=Kojima%20Nobuyasu%2C%20%E3%80%8CHow%20the%20acting%20superintendent%20of%20Sensoji%20was%20appointed%20in%20the%20late%20early-modern%20period%E3%80%8D%20%28translated%3B%20o)
- **Rests on it:** "City temples: their precincts, buildings and monks (garan)" (`research/questions/0227-city-temples-the-precinct-its-halls-bell-tower-and-pagoda-garan.html`).
- **How it was read before (the entry's own notes):** READ 2026-09-27 by a source-reader (feature 272 B37); fetched with curl and read through pdftotext, the fetch tool returning only the PDF's bytes
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 406 (feature 309).

### H7. [diagram] Shaw, "The excavation of a late 15th- to 17th-century tanning complex at The Green, Northampton", Post-Medieval Archaeology 30(1), 1996 (`northampton-tannery-1996`)

- Mark: [ ] downloaded | [x] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](https://doi.org/10.1179/pma.1996.002)**
- Fallback: [Google: Shaw, "The excavation of a late 15th- to 17th-century tanning complex at The Gre](https://www.google.com/search?q=Shaw%2C%20%22The%20excavation%20of%20a%20late%2015th-%20to%2017th-century%20tanning%20complex%20at%20The%20Green%2C%20Northampton%22%2C%20Post-Medieval%20Archaeol)
- **Rests on it:** "How our maps site tanning yards" (`research/questions/0193-tanning-yards.drawing.html`); "Tanning yards" (`research/questions/0193-tanning-yards.html`).
- **How it was read before (the entry's own notes):** READ 2026-09-12: the publisher's abstract, which the DOI address serves to a reader in a browser and which the OpenAlex public API republishes in full as an inverted index, reconstructed here and checked for gaps; the article body is closed - Unpaywall and OpenAlex both report no open copy, and the publisher's own page and the Ingenta copy refuse every automated client
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 403 (feature 309).

## Tier 2 - no claim rests on it (8)

No footnote cites these: each is kept as a record of what was searched, or named only in an absence note that already says
it could not be read. What could be wrong is the registry entry's own description of the source.

### H8. [diagram] Kushiro Mire alder invasion, Ecohydrology & Hydrobiology 2014 (`kushiro-mire-2014`)

- Mark: [ ] downloaded | [x] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](https://www.sciencedirect.com/science/article/abs/pii/S1642359314000706)**
- Fallback: [Google: Kushiro Mire alder invasion, Ecohydrology & Hydrobiology 2014](https://www.google.com/search?q=Kushiro%20Mire%20alder%20invasion%2C%20Ecohydrology%20%26%20Hydrobiology%202014)
- **Rests on it:** no claim - no footnote cites it; its registry entry is kept as the record of what was searched.
- **How it was read before (the entry's own notes):** READ 2026-08-26 - abstract | 2026-09-06, feature 195 | the entry stays as the record of what was searched
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 403 (feature 309).

### H9. [diagram] Studies in Chinese Religions 5(2), "Giving while keeping: inexhaustible treasuries and inalienable wealth in medieval China" (`inexhaustible-treasuries`)

- Mark: [ ] downloaded | [x] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](https://doi.org/10.1080/23729988.2019.1639463)**
- Fallback: [Google: Studies in Chinese Religions 5(2), "Giving while keeping: inexhaustible treasuri](https://www.google.com/search?q=Studies%20in%20Chinese%20Religions%205%282%29%2C%20%22Giving%20while%20keeping%3A%20inexhaustible%20treasuries%20and%20inalienable%20wealth%20in%20medieval%20Ch)
- **Rests on it:** no claim - it is named only in an absence note on "Temple clergy, their families, and how a temple earned its keep" (`research/questions/0232-temple-clergy-their-families-and-how-a-temple-earned-its-keep.html`), which already says it could not be read.
- **How it was read before (the entry's own notes):** unfetched 2026-08-28 | 2026-09-06, feature 195 | the entry stays as the record of what was searched. 2026-09-27 (feature 272 T): the author is Neil Schmid (Crossref); the ResearchGate copy and the publisher's page both return 403 to curl; on the GM's TO-DOWNLOAD list. The treasury and the 713 order are now cited to wujinzang-zhwiki; the MOTIVE of the order rests on this paper alone
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 403 (feature 309).

### H10. [diagram] Baidu Baike, 村庙 (village temple) (`cunmiao-baike`)

- Mark: [x] downloaded | [ ] partial (abstract or excerpt) | [ ] paywalled | [ ] not found
- [ ] Found elsewhere (only with downloaded or partial) - where:
- Saved as (optional, the file's name):
- Marks recorded 2026-10-03

- **[The cited page](https://baike.baidu.com/item/%E6%9D%91%E5%BA%99/3494869)**
- Fallback: [Google: Baidu Baike, 村庙 (village temple)](https://www.google.com/search?q=Baidu%20Baike%2C%20%E6%9D%91%E5%BA%99%20%28village%20temple%29)
- **Rests on it:** no claim - no footnote cites it; its registry entry is kept as the record of what was searched.
- **How it was read before (the entry's own notes):** SUMMARY-ONLY (2026-09-27); the page refused the fetch with HTTP 403 | 2026-09-27, feature 268 | the entry stays as the record of what was searched
- Blocked by: the archive's retry on 2026-10-02 - partial HTTP 403 (feature 309).

