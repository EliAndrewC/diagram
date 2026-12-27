# The maps drawn, rolled and read back.

# ONE RUST DRIVER FOR EVERY POOL MAP (feature 449 T221, rebuilt from F449/derivations/T219-pipeline.md): the walk's kind
# names the engine and the spec, the generation cache (rust/gate/crates/pool/src/cache.rs) serves the map or draws it. The two
# `--no-cache` stanzas this recipe had are its keep now: an entry drawn with the picture skipped serves only a run that skips it, and a
# modal or page asset is one of the reads every sheet reports (a miss among them), its change regenerating the sheets that read it.
map:            ## [maps] draw ONE pool map through the generation cache (Rust since 449 T221) - a hamlet, a generated compound or a hand sheet - and say CACHED, REGENERATED (with why) or FROZEN   MAP=pool/<tier>/<map> (or a file in it, or its name; --all: every live map)
##  MAP=<folder|spec>  the map: its folder pool/<tier>/<map>, any file in it (its .spec.json, .compound.json or .svg), or its bare name
	@if [ -n "$(GEN)" ]; then printf 'make map: GEN= went with the .gen.py files (feature 449 T221) - name the map: make map MAP=%s\n' "$$(dirname "$(GEN)")" >&2; exit 2; fi
	@if [ -z "$(MAP)" ]; then printf 'make map: MAP= is required - the map'\''s folder, a file in it, or its name, e.g. make map MAP=pool/magistracies/ubame-magistracy, make map MAP=pool/hamlets/sawada/sawada.spec.json, or make map MAP=--all for every live map\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool map "$(MAP)"
	@$(MAKE) --no-print-directory pool-index-if-stale
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure maps-moved $(if $(filter --all,$(MAP)),,--only "$(MAP)")

# THE ONE SELF-SCOPING COMMAND (GM 2026-08-23; rebuilt in Rust by feature 449 T252 on the GM's 2026-11-22 ruling): the
# scope is read from how the last run went (.git/maps-state.json), never chosen by the session - the tier table and why are
# rust/gate/crates/pool/src/maps.rs
maps:           ## [maps] draw and check the pool, picking its own scope from how the last run went: after a failure (or none) each tier's reference map alone, stopping at the first problem and widening once clean; after a pass every tier whole, every failure reported (449 T252)   [SCOPE=reference|all] [TIER=hamlets|building-maps]
##  SCOPE=reference|all  override the scope; by default it picks its own - the reference maps alone after a failed run, every tier whole after a clean one
##  TIER=<row>           one row of the tier table (hamlets, building-maps)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool maps $(if $(SCOPE),--scope "$(SCOPE)",) $(if $(TIER),--tier "$(TIER)",)
	@$(MAKE) --no-print-directory pool-index-if-stale

maps-moved:     ## [maps] which live maps' drawings (the generation cache's artifacts) moved against HEAD's - the mirror's render-sync drawing, wherever HEAD's inputs for a map are the mirror's; else NOT COMPARED with why, never unchanged (feature 429; 449 T230)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure maps-moved --root "$$(git rev-parse --show-toplevel)"

# THE DRIVER, NO PYTHON BETWEEN (feature 444 T36; the GM 2026-11-07: "Why does `make hamlet` run Python at all?"): the Python
# `l7r-gate rust hamlet` only put the command together and its start was ~20 ms of a ~110 ms map (measured 2026-11-07).
# THROUGH THE LAUNCHER'S HAMLET ARM (470 T46): `cargo run --release` compiled rust/phases with no build slot and wrote no Phase line
# (470 T42's census), a second release build of the engine beside the arm's tool-profile one that `make map` already runs. The arm
# builds only where rust/phases or the workspace's files are newer than its binary, under a wide slot, booked `tool-build`, then execs it
HAMLET_RUN = "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" hamlet

seeds:          ## [maps] NO FIXED SEEDS: the known-failing pool (docs/settings/known-seeds.txt) rolled again - a seed that now rolls clean dropped - and N fresh seeds of each field form from a start the clock draws, a failing one added to the pool; refuses while any fails. make done runs it at rust-only (feature 444 T36; the GM 2026-11-07)   [N=200]
	@$(HAMLET_RUN) --seeds "$(CURDIR)/docs/settings/known-seeds.txt" $(or $(N),200)

cohort-seeds:   ## [maps] which seeds found which failure, the fewest first seeds that find them all, and the fresh-seed rate (feature 375, 386)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" cohort seeds

cohort:         ## [maps] roll N cohort seeds through the Rust driver, one line a seed, each refusal or broken rule named, the time taken (feature 444 T42)   [N=48] [SEED=1] [FIELD=polder_grid|mulberry_dike_fishpond]
	@$(call TIMED,cohort,cohort,$(HAMLET_RUN) --cohort $(or $(SEED),1) $(or $(N),48) $(FIELD))

# THE LANDING COHORT HAS NO ROLLER WHILE THE PORT SWITCH STANDS AT rust-only (feature 449 T223): its recipe rolled the Python cohort and
# wrote the .git/l7r-records/cohort-log/ record `l7r-gate cohort check` reads, and went with the Python driver (feature 444 T39), leaving a .PHONY name
# with no rule - `make land` at `integrated` ran it, passed having rolled nothing, and landed. `make cohort` (the Rust driver) writes no
# such record, so it cannot stand in. Feature 444 FR-023 brings the landing cohort back when the switch is thrown to `integrated`; until a
# roller writes that record, the target refuses rather than pass. At rust-only nothing calls it: `make land` skips it, cohort-gate.sh notes it.
# PROCESS: NO_KNOWN_REGRESSION_LANDS.cohort_required
cohort-landing: ## [maps] the landing cohort a GATED landing owes at the port switch's `integrated` (feature 386, 444 FR-023): REFUSES - no roller writes its .git/l7r-records/cohort-log/ record since the Python driver was deleted (444 T39); at rust-only nothing owes it (449 T223)
	@printf 'cohort-landing: REFUSED - no landing cohort can be rolled. The Python driver that rolled it and wrote its .git/l7r-records/cohort-log/ record is deleted (feature 444 T39), and `make cohort` (the Rust driver) writes no record `l7r-gate cohort check` reads.\nThe port switch stands at %s. At rust-only no landing owes the cohort (444 FR-023) and nothing runs this; at integrated a landing owes it, so a roller writing that record is owed before one can land (or the switch goes back to rust-only: make switches).\n' "$$("$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" cohort port)" >&2; exit 2

hamlet:         ## [maps] roll one pool hamlet with the Rust driver (feature 444 T42): its map and record written beside the spec, the wall time printed   SPEC=pool/hamlets/<name>/<name>.spec.json
	@if [ -z "$(SPEC)" ]; then printf 'make hamlet: SPEC=pool/hamlets/<name>/<name>.spec.json is required\n' >&2; exit 2; fi
	@$(HAMLET_RUN) "$(abspath $(SPEC))"

placement-stages: ## [maps] the stage-by-stage walk-through page - FROZEN (feature 444 amendment 11): generated from the deleted Python engine, kept as the Rust port's reference until a page from the Rust driver replaces it
	@printf 'placement-stages: FROZEN - docs/generated/placement-stages-frozen/hamlet-placement.html was generated on 2026-10-31 from main'\''s Python hamlet engine, since deleted, and is kept as the temporary reference the Rust port is judged against (feature 444 amendment 11, FR-024 part 1); nothing regenerates it until a page from the Rust driver replaces it\n'

pool-index:     ## [maps] write the pool index, pool/index.html: every map of both trees, grouped by tree and tier, from the Rust pool walk (449 T220); rewritten only when it differs, and a folder the walk cannot classify named
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool index

# THE WALK IS THE STALENESS CHECK (feature 449 T220): the index is composed from one listing of each pool directory and written only when
# it differs from the page on disk, so this is the same command as pool-index, quiet; the name stays because sync-with-main.sh calls it.
# It runs the gate binary there is, stale or not (L7R_GATE_STALE_OK): the edit hook's sync-in runs it, and a merge that moved a gate source
# would otherwise rebuild l7r-gate there (tens of seconds) for an index; 0.02 s with the binary built (measured 2026-11-19). A stale
# binary older than the `pool` verb fails, and only then is the gate built.
pool-index-if-stale: ## [maps] {internal} the pool index, written only when it differs (sync-in calls it)
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; L7R_GATE_STALE_OK=1 "$$g" pool index >/dev/null 2>&1 || "$$g" pool index >/dev/null

compound:       ## [maps] compose a compound sheet from its feet-based program, drawn whole by the compound generator (Rust since 449 T152, `l7r-building-maps`) - a starting point the GM then refines by hand   SPEC=<map>.compound.json
##  SPEC=<map>.compound.json  the program; the sheet, its picture and its page are written beside it as <map>.svg, .png, .html
	@if [ -z "$(SPEC)" ]; then printf 'make compound: SPEC=<map>.compound.json is required - e.g. make compound SPEC=pool/magistracies/county-magistracy-example/county-magistracy-example.compound.json\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" building-maps compound "$(SPEC)"

# MAIN'S RENDERS, THE RUST ONLY (feature 449 T222): every live map drawn or served through the generation cache, then the pool index, then
# the record's site built when its stamp differs from its inputs - the three duties render_cache.py held, its log's three lines. A map that
# fails stops neither later step (the driver draws every other map first; the index and the site do not depend on one map), and the
# recipe exits 1 at the end, so the runner's status file says FAILED. `guard` keeps it out of main's tree but under DIAGRAM_ALLOW_MAIN=1,
# which sync-with-main.sh sets under the sync lock. It renders the tree it runs in: render_cache's ARGS (--skill-dir/--main-repo) are taken
# only where they name that tree - a tree's sync-with-main.sh not yet merged past T222 still passes main's own path - and refused otherwise.
# PROCESS: MAP_CHECKS_WAIT_ON_SWITCH.map_paths_skipped
# PROCESS: FAILED_MAP_STOPS_NO_OTHER.later_steps_run, FAILED_MAP_STOPS_NO_OTHER.failure_kept
# PROCESS: RENDERS_DERIVED_NOT_TRACKED.redrawn_on_need
render-sync: guard ## [maps] {internal} regenerate MAIN's renders (called by sync-with-main.sh; not for hand use): every live map, the pool index, the record site
	@here="$$(cd "$$(git rev-parse --show-toplevel)" && pwd -P)"; set -- $(ARGS); while [ $$# -gt 0 ]; do \
	  case "$$1" in --skill-dir|--main-repo) [ "$$(cd "$${2:-/nonexistent}" 2>/dev/null && pwd -P)" = "$$here" ] || { printf 'render-sync: ARGS names %s %s, not this tree - it renders the tree it runs in (feature 449 T222): cd there and run it with no ARGS\n' "$$1" "$${2:-<nothing>}" >&2; exit 2; }; shift 2 ;; \
	  *) printf 'render-sync: ARGS holds %s, which it does not take - it renders the tree it runs in (feature 449 T222): cd there and run it with no ARGS\n' "$$1" >&2; exit 2 ;; esac; done
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; root="$$(git rev-parse --show-toplevel)"; failed=""; \
	"$$g" switches map-skip "render-sync's maps (pool map --all)" || "$$g" pool map --all || failed="$$failed a map (above)"; \
	"$$g" pool index || failed="$$failed the pool index"; \
	if site=$$("$$g" record site-stale --root "$$root"); then printf "render-sync: the record's site %s (research/site/index.html)\n" "$$site"; else failed="$$failed the record's site"; fi; \
	[ -z "$$failed" ] || { printf 'render-sync: FAILED -%s; every other step ran\n' "$$failed" >&2; exit 1; }

# ---- cheap: they read a recorded artifact ----

pack-audit:     ## [diagnostics] empty space and geometry in a HAND-DRAWN compound SVG (Rust since 449 T175, `l7r-building-maps`)   ARGS=<in.svg>
##  ARGS=<in.svg>  the compound SVG to measure
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" building-maps pack-audit $(ARGS)

sheet-render:   ## [maps] render a hand-drawn building or compound sheet with its captions placed by the ONE placer (feature 286; Rust since 449 T152, `l7r-building-maps`)   SHEET=<svg> OUT=<png>
##  SHEET=<svg>         the hand-drawn sheet (its drawing and its captions' declarations)
##  OUT=<png>           the picture to write
	@if [ -z "$(SHEET)" ] || [ -z "$(OUT)" ]; then printf 'make sheet-render: SHEET=<svg> and OUT=<png> are required - e.g. make sheet-render SHEET=pool/<tier>/<map>/<map>.svg OUT=/tmp/<map>.png\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" building-maps sheet-render "$(SHEET)" "$(OUT)"

page-lit:       ## [diagnostics] light ONE class on a map's page and report which classes' pixels change   MAP=<page.html> CLASS="<key>" [VECTOR=1] [OUT=lit.png]
##  the reviewer's page measurement (feature 231): raster mode at the opening view, VECTOR=1 past the switch (Rust since 449 T150, `l7r-building-maps`, the browser `l7r-browser lit`)
	@if [ -z "$(MAP)" ] || [ -z "$$CLASS" ]; then printf 'make page-lit: MAP=<page.html> CLASS="<class key>" are required - e.g. make page-lit MAP=pool/hamlets/kuwabata/kuwabata.html CLASS="mulberry dike"\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" building-maps page-lit "$(MAP)" "$$CLASS" $(if $(VECTOR),--vector,) $(if $(OUT),--out "$(OUT)",)

picture-diff:   ## [diagnostics] two renders compared: the differing share, the max delta, the bbox, and whose ink   A=<png|svg> B=<png|svg> [PAGE=<the new .html>]
##  the reviewer's picture measurement (feature 231); an SVG argument is rendered by the engine's own rasterizer,
##  and PAGE names the rendered page whose own id map says which class each differing pixel lies on (Rust since 449 T150, `l7r-building-maps`)
	@if [ -z "$(A)" ] || [ -z "$(B)" ]; then printf 'make picture-diff: A=<render> B=<render> are required - e.g. make picture-diff A=main.png B=pool/hamlets/kuwabata/kuwabata.svg PAGE=pool/hamlets/kuwabata/kuwabata.html\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" building-maps picture-diff "$(A)" "$(B)" $(if $(PAGE),--page "$(PAGE)",) $(if $(SVG),--svg "$(SVG)",)

notes-census:   ## [diagnostics] refresh the derived counts inside each map's notes census block (Rust since 449 T170, `l7r-building-maps`)   M="pool/hamlets/*/*.json"
##  M=<glob>  which manifests to refresh (default: every manifest in both pool trees)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" building-maps notes-census $(or $(wildcard $(M)),$(wildcard pool/*/*/*.json) $(wildcard pool/legacy/*/*/*.json))

building-programs: ## [docs] render each declared building type's required-items table into its program, map-data/buildings/programs/<tier>.md, from map-data/buildings/types.json (feature 254; Rust since 449 T168, `l7r-building-maps`)   CHECK=1: exit 1 if stale
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" building-maps building-programs $(if $(CHECK),--check,)
