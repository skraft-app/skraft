---
status: built
code: [crates/i18n/src/lib.rs, crates/i18n/src/tests.rs, crates/i18n/build.rs, locales/fr.yml, locales/en.yml, locales/de.yml, apps/skraft/src/system/language.rs, apps/skraft/src/system/separators.rs]
---

# Texts and languages

How every text the user sees reaches the screen: the catalogs, their keys and conventions, the
platform's key names, the system's number separators and the tests that keep the catalogs
whole.

## Catalogs

Every text the user sees is in a YAML catalog, one file per locale in `/locales`: `fr.yml`,
the reference, where the comments say where each text shows, `en.yml` (American English) and
`de.yml` (German, which may lag: [Catching up](#catching-up)).
The `skraft-i18n` crate compiles them in with rust-i18n and is the only way to them:
`t!("menu.file.open")`, `t!("status.save_failed", error = e)`. The code holds no user-visible
string. The current locale is `skraft-i18n`'s own (`set_locale`), French until one is set:
rust-i18n's starts in English.

## Conventions

- **Keys** are paths that follow where the text shows: `menu.*`, `toolbar.*`, `ribbon.*`,
  `titlebar.*`, `tabs.*`, `start.*`, `option_bar.*`, `prefs.*`, `panel.entity_info.*`,
  `panel.navigator.*`, `toast.*`, `notice.*`, `status.*`, then per tool
  `tool.<tool>.{name, hint.*, vcb.*, option.*, say.*}`, `infer.*`, `operation.*` (Undo /
  Redo), `unit.*`, `default_name.*` and `error.{expr, model, file, kernel, worker,
  preferences}.*`. A text shown in two places has two keys — which may share their words
  through `common`.
- **Shared terms**: `common.*` holds generic terms (Undo, Erase, Copy, Grid…), named by meaning
  (`common.undo`, not after the French « Annuler », which is also a dialog's Cancel). A text
  takes one in with **`$t(key)`** — `menu.edit.undo_op: "$t(common.undo) %{op}"` — resolved at
  lookup (`skraft_i18n::resolve`), nested references too, before the placeholders are
  filled. Any key can be referred to; a term is taken as is (no change of case), so one used
  inside a sentence is written in the sentence. Each locale chooses its own references.
- **Tool names** (`tool.<tool>.name`, also the commands' and ribbon buttons' labels): a verb in
  the infinitive whenever the tool is an action — « Sélectionner », « Effacer », « Copier en
  ligne », « Unir », « Mesurer un angle » — a noun only where no verb fits without ambiguity (« Plan de
  coupe »: « Couper » is the clipboard's Cut; « Profil »). The drawing tools are named by what
  they make — « Cuboïde », « Cylindre », « Prisme », « Tournage » — their ribbon group,
  « Dessiner », giving the verb.
- **English** (`en.yml`): natural English ([Writing English](../english.md)), American spelling; title case for menu items, commands, tool names,
  buttons and option labels (« Paste in Place », « Copy Along Line »), sentence case for hints,
  tips and messages. The words of OpenCutList's English for the tools and notions they share
  (Part, Module, Blank, Machining, Stretch, Distribute, Edge to Edge…), SketchUp's for the
  rest (Instance for « exemplaire », Make Unique, Entity Info, Outliner, Section Plane, Zoom
  Extents). The tool names keep the French rule: an imperative verb for an action (« Erase »,
  « Unite », « Subtract »), what it makes for a drawing tool (« Cuboid », « Prism », « Lathe »).
- **Values** are named, `%{name}`, and few: a sentence is one key, but a label built from
  parts stays built by the code ("Edge × red axis" is `infer.edge`, "×", `infer.line.axis`).
- **No ellipsis** (…) in a catalog: the code adds it (`skraft_i18n::ellipsis`), the same
  for every language — "Open…" is `menu.file.open` + `…`. A sentence it would cut in the middle
  is two keys (`status.computing`, `status.computing_cancel`). A test checks it.
- **Plurals**: a key and its `_plural` form (OpenCutList's convention), picked by `tp!(key,
  count)` with the locale's rule (French: 0 and 1 singular). Languages with more plural forms
  are not handled.
- **Errors** are typed (`model::Error`, `Refusal`, `FileError`, `ExprError`, `kernel::Error`):
  their `Display` looks up one key per kind. SolidCore's own messages stay in English inside.
- **Platform**: hints and shortcuts name keys as the platform does (Option / Ctrl, `⇧⌘Z` /
  `Ctrl+Shift+Z`); the app tells `skraft-i18n` whether it runs on a Mac (`ctx.os()`, right
  in the browser too).

### Catching up

French and English are written with the code: a merge without either fails the tests. The other
languages (German) may lag between two versions, so that translating delays no merge nor push:
a text missing there shows in English (`fallback` in `skraft-i18n`, then French), and
`scripts/check.sh` only counts what is lacking. `skraft-guide catalogs` lists it. They are
caught up before a version's tag, `scripts/check.sh --release` refusing it while they lag
(`skraft_i18n::may_lag`, `lag`, `translations_held`).

A French text whose meaning changed under the same key is not seen by any check: catching up
starts with `git diff <last tag> -- locales/fr.yml`.

### German glossary

The German word of each notion, one per notion, used in every text. *Source*: **O** the German
of OpenCutList's catalog, **G** the glossary of its translation site
(localize.opencutlist.org, the word to prefer), **—** chosen here, to be
read again first by a German speaker of the trade. Commands are in the infinitive (« Teil
strecken »), hints too (« Klicken »); a sentence that must address the user says « Sie », as
OpenCutList does. The guide's German follows [Writing German](../german.md).

| French | English | German | Source |
|---|---|---|---|
| Pièce | Part | Teil (n.) | O G |
| Module | Module | Modul (n.) | O |
| Composant | Component | Komponente (f.) | O G |
| Exemplaire | Instance | Instanz (f.) | O G |
| Rendre unique, Faire une pièce à part | Make Unique | Eindeutig machen | O |
| Corps | Body | Körper (m.) | — |
| Brut | Blank | Rohling (m.) | — |
| Usinage | Machining | Bearbeitung (f.) | O G |
| Composition | Composition | Komposition (f.) | — |
| Arête | Edge | Kante (f.) | O |
| Face | Face | Fläche (f.) | O G |
| Aire (d'une face, d'une pièce) | Area | Flächeninhalt (m.), never Fläche alone | — |
| Axe | Axis | Achse (f.) | O |
| Longueur, largeur, épaisseur | Length, width, thickness | Länge, Breite, Dicke | O |
| Cuboïde | Cuboid | Quader (m.) | — |
| Cylindre | Cylinder | Zylinder (m.) | O |
| Prisme | Prism | Prisma (n.) | O |
| Prisme régulier | Regular Prism | Regelmäßiges Prisma | — |
| Tournage | Lathe | Drehkörper (m.) | — |
| Profil | Profile | Profil (n.) | — |
| Déplacer | Move | Verschieben | O |
| Faire pivoter | Rotate | Drehen | — |
| Retourner | Flip | Spiegeln | O |
| Copier en ligne | Copy Along Line | Entlang Linie kopieren | O |
| Copier en grille | Copy on Grid | Im Raster kopieren | — |
| Répartir | Distribute | Verteilen | O |
| Étirer | Stretch | Strecken | O |
| Plan de coupe (d'un étirement) | Cutting Plane | Trennebene (f.), never Schnittebene | O G |
| Réorienter | Reorient | Neu ausrichten | — |
| Arrondir, arrondi, congé | Round, fillet | Abrunden, Abrundung (f.) | — |
| Chanfreiner, chanfrein | Chamfer | Anfasen, Fase (f.) | O (Fase) |
| Effiler, effilement | Taper | Verjüngen, Verjüngung (f.) | — |
| Trancher | Slice | Zerschneiden | — |
| Rogner | Trim | Kürzen | — |
| Panneauter, panneautage | Panel, paneling | Beplanken, Beplankung (f.) | O |
| Unir | Unite | Vereinigen | — |
| Soustraire | Subtract | Abziehen | — |
| Intersecter | Intersect | Verschneiden | O |
| Empreindre, empreinte | Imprint | Einprägen, Abdruck (m.) | — |
| Aplatir | Flatten | Zusammenführen | — |
| Jeu | Clearance | Spiel (n.) | O (Breitenspiel) |
| Peindre | Paint | Einfärben | O |
| Matière | Material | Material (n.) | O G |
| Bois massif | Solid Wood | Massivholz (n.) | O G |
| Panneau | Sheet Goods | Platte (f.) | O G |
| Barre | Bar | Stange (f.) | O G |
| Chant (plaqué) | Edge Banding | Kantenband (n.) | O G |
| Revêtement | Covering | Beschichtung (f.) | — |
| Finition | Finish | Oberflächenbehandlung (f.) | — |
| Fil | Grain | Faserverlauf (m.) | O G |
| Liste des pièces | Parts List | Stückliste (f.) | — |
| Dimensions de débit | Cutting Dimensions | Rohmaße (n. pl.) | O G |
| Épaisseur brute | Rough Thickness | Rohdicke (f.) | G |
| Surcote | Allowance | Übermaß (n.) | O G |
| Débit, capable (colonnes) | Cut, finished | Roh, Fertig | — |
| Couche (d'une pièce collée) | Layer (of a glued-up part) | Lage (f.) | O |
| Pièce cintrée | Bent part | Gebogenes Teil (n.) | — |
| Âme | Core | Kern (m.) | — |
| Bois de bout | End grain | Hirnholz (n.) | — |
| Cernes | Growth rings | Jahresringe (m. pl.) | — |
| Calepinage | Cutting Diagram | Schnittplan (m.) | O G |
| Chute (d'un calepinage) | Offcut | Verschnitt (m.) | O G |
| Chute gardée, à débiter | Offcut kept, in stock | Rest (m.) | O G |
| Contour | Outline | Kontur (f.) | O |
| Perçage, perçage borgne, traversant | Bore, blind bore, through bore | Bohrung (f.), Sackloch (n.), Durchgangsloch (n.) | O (Bohrung) |
| Poche | Pocket | Tasche (f.) | — |
| Feuillure | Rabbet | Falz (m.) | — |
| Encoche | Notch | Ausklinkung (f.) | — |
| Découpe | Cutout | Ausschnitt (m.) | — |
| Débord (d'un usinage) | Overflow | Zugabe (f.) | O (Bearbeitungszugabe) |
| Calque | Layer | Layer (m.) | O |
| Trait, remplissage | Stroke, fill | Linie (f.), Füllung (f.) | — |
| Formes des pièces | Part shapes | Formen der Teile | O |
| Face, contre-face (d'une pièce) | Face, back face | Vorderseite, Rückseite (f.) | O |
| Mise en plan | Drawing | Zeichnung (f.) | O |
| Feuille | Sheet | Blatt (n.) | — |
| Cartouche | Title Block | Schriftfeld (n.) | — |
| Vue | View | Ansicht (f.) | O |
| Orienter une vue | Orient a view | Ausrichten | — |
| Vue éclatée, éclaté | Exploded view, Explode | Explosionsdarstellung (f.), Explosion (f.) | O |
| Repères (d'une vue) | Part Marks | Positionsnummern (f. pl.) | — |
| Repère (d'une pièce dans la liste) | Mark | Nummer (f.) | — |
| Nomenclature | Parts List (on a sheet) | Stückliste (f.) | — |
| Mettre en plan | Lay Out | Zeichnung erstellen | — |
| Cote, coter | Dimension | Maß (n.), Bemaßen | — |
| Flèche d'arc | Arc Rise | Stichhöhe (f.) | — |
| Cotes cumulées | Running Dimensions | Steigende Bemaßung (f.) | — |
| Annotation | Note | Hinweistext (m.) | — |
| Encombrement | Overall dimensions | Gesamtmaße (n. pl.) | — |
| Traits d'axe | Center lines | Mittellinien (f. pl.) | — |
| Échelle | Scale | Maßstab (m.) | O |
| Plan de coupe (de la vue) | Section Plane | Schnittebene (f.) | — |
| Guide | Guide | Hilfslinie (f.) | — |
| Grille | Grid | Raster (n.) | O |
| Espace de travail | Workspace | Arbeitsbereich (m.) | — |
| Préréglage | Preset | Voreinstellung (f.) | O G |
| Préférences | Preferences | Einstellungen (pl.) | O G |
| Presse-papiers | Clipboard | Zwischenablage (f.) | O G |
| Maj | Shift | Umschalttaste (f.), Umsch | G |
| Effacer, supprimer | Erase, delete | Löschen | O |
| Annuler (défaire) | Undo | Rückgängig | — |
| Rétablir | Redo | Wiederholen | — |
| Annuler (renoncer) | Cancel | Abbrechen | O |

## Numbers and locale

- **Numbers** follow the system's regional settings, not the texts' language: at start the app
  reads its decimal separator, and its list separator where it has one (`src/separators.rs`: macOS `NSLocale`, Windows `GetLocaleInfoEx` `LOCALE_SDECIMAL`
  / `LOCALE_SLIST`, Linux the numeric locale by `localeconv` on its own thread's locale, the
  browser `Intl.NumberFormat`) and gives them to `skraft-i18n` (`set_separators`).
  Without a list separator (all but Windows) it follows from the decimal one: `;` after `,`,
  `,` after `.`; only `;` or `,`, never the decimal one. Until then, headless and in the tests,
  `,` and `;` (`with_separators` sets others on one thread, for the tests). Numbers are
  written with the decimal separator (`number`); typed values always separate a list with
  `;`, and with `,` too when it is the list separator (then not a decimal point). Lists are
  written with the list separator, the hints' examples too (`%{list}` in the catalogs,
  `tools::list_separator`), so a hint shows what the measurements box shows.
- **Money** too: the same place reads the thousands' separator and the side the currency's symbol goes
  (macOS `NSNumberFormatter`'s currency pattern, Windows `LOCALE_STHOUSAND` and `LOCALE_ICURRENCY`, Linux
  the monetary locale, the browser a currency's `Intl.NumberFormat`) and gives them to `skraft-i18n`
  (`set_money_format`; `with_money_format` in the tests). `money` writes every amount
  ([Properties](../model/properties.md#money)); what the system does not say is `1 240,00 €`.
  On macOS, `target/debug/skraft -AppleLocale en_US` runs the app with another region's settings, the
  system's left alone.
- **Dates** follow the texts' language: the catalogs' `date` orders the day, the month and the
  year (`17/12/2026`, `12/17/2026` in American English, `17.12.2026` in German), read by
  `system::dates::format` alone.
- **Locale**: the system's by default — the first of its preferred languages with a catalog,
  matched by language (`fr-CA` takes `fr`), else English (`skraft_i18n::system_locale`,
  `SYSTEM_FALLBACK`); read by `src/language.rs` with the `sys-locale` crate (macOS and Windows'
  preferred languages, Linux's `LANGUAGE` / `LC_*` / `LANG`, the browser's
  `navigator.languages`). Or one chosen in the preferences (General › Language, whose first
  entry is the system's), applied at once — egui draws every frame
  and nothing caches a text. Texts already in the status bar stay as they were. egui ids never
  come from a text (fixed `id` / `id_salt`), so a window or a section keeps its state across a
  change of language.

## Checks

- **Checked by the tests** (`crates/i18n`): every key the sources use is in `fr.yml` with the
  placeholders the call fills (references resolved), every key there is used by the code or by
  a reference, every `$t(…)` leads to a key of its locale without a cycle, and every other
  locale has the same keys and placeholders (those that may lag, before a tag only:
  [Catching up](#catching-up)). Keys are therefore always literals. No text of `en.yml` holds
  one of the common British spellings.
