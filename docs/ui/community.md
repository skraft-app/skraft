---
status: built
code: [apps/skraft/src/system/community.rs, apps/skraft/src/system/http.rs, apps/skraft/src/dialogs/support.rs, apps/skraft/src/window/start.rs, apps/skraft/src/window/titlebar.rs]
---

# Community: news and support

Skraft is funded by donations, through its collective on Open Collective
(`opencollective.com/skraft`, hosted by Open Source Europe). The app shows the collective's
latest news on the start page and asks for support from a button of the title bar, whose box
lays out the tiers and the donors. Everything comes from a file `skraft.app` publishes; the app
never calls Open Collective itself.

Decision record: [The app reads the community's data from a file skraft.app publishes](../decisions/0093-community-data-published-by-the-site.md)

## What the user sees

- **« ♥ Soutenir »**, in the title bar ([Title bar](title-bar.md)), at the right before the
  control channel's mark and the preferences: the bar's only coloured button, filled pink, always
  there, on the desktop and the web (`app.support`, also in the palette). It opens the box.
- **The box « Soutenir Skraft »**, a modal box (a question: Esc, Enter or a click beside it
  closes it), from its top:
  - why give: Skraft is open source, open to all and independent, and moves forward only
    through donations. The texts never say « gratuit », nor « free software » in English: the
    software is open, not without price. Under it, « En savoir plus sur le financement de
    Skraft ↗ », the guide's page (`support`) in the interface's language;
  - **the tiers** (below), under « Offrir chaque mois » when they are all monthly;
  - « Ou faire un don libre, une seule fois ↗ », as quiet as a weak text: the free gift's
    checkout. Then, small, that donations are received and published on Open Collective,
    every expense visible;
  - **who gives**: the patrons first (larger rounds, their name bold, « Mécène » under it, two
    on a line), then the latest donors, three on a line; then « et N autres ↗ », as quiet as
    the free gift, to all of them on Open Collective. Their count and what came in over
    the last 30 days at the right of the title. None yet: « Soyez le premier à soutenir
    Skraft ! ».
  - Nothing ever read (offline at the first launch): the tiers give way to one main button,
    « Contribuer sur Open Collective ».
- **A donor** is their picture when they have one of their own on Open Collective, else their
  initials, white, on a colour of their name; an anonymous one is « Anonyme », a grey « ? ».
  A click on a name opens their profile, except an anonymous's or a guest account's, which have
  none.
- **The news**, on the start page under the recent files ([Start page](file-tabs.md#start-page)):
  « Actualités », « Toutes les actualités ↗ » at its right end, then cards two recent files
  wide, as many as a line of recent files has pairs (two, one when narrow): the news' picture
  on the left (cut to its place), its title, the day it was published under it as the recent
  files' (« Hier »…), a line or two of its summary. A click opens it. No news read: no section.
  On the web too, under the buttons.
- **« Afficher les actualités »** (general preferences, on by default): off, the start page
  has no news and nothing is read at launch; the box still reads the data when it opens.

## Tiers

Each tier is a tile, a click opening its checkout on Open Collective (`?interval=month` for a
monthly one). The tiles' layout follows a pricing rule: an odd line has a middle, which people
choose most (the compromise effect), and a dearer tier apart is the anchor the others are
weighed against.

- **The gifts** (Open Collective's type *Don*, recurring), the cheapest first, on a line of
  three at most: their name, their amount large in pink and « / mois », their sentence on three
  lines, who gives at them (five rounds and « 7 personnes »). The middle one of three is
  ringed in pink, « Suggéré » on its top edge.
- **The memberships** (type *Adhésion*) under them, each across the box: a status the gifts do
  not give, « Mécène » after the name. Their givers are the patrons of the list.
- **A tile has room for who gives only when someone does** at a tier of its line.
- Their names and sentences are the catalogs' (`support.tier.<key>`), translated: the sentence
  weighs the sum against what Skraft saves (« Une seule erreur de cote évitée et c'est
  remboursé »); every tier gives the same thanks. A tier the catalogs do not know shows Open
  Collective's name, without a sentence. The amounts are Open Collective's: changing one needs
  no build.
- Today: Un sandwich 5 €, Un déjeuner 15 € (suggested), Un livre 25 €, all monthly gifts; Un bon
  outil 100 €, a membership; a free gift from 10 €.

**Why a key per tier, by its id:** Open Collective makes a tier's slug from its name and lets no
one choose it; the site maps each tier's id, which a rename keeps, to the app's key
(`community-tiers.json`).

## The data

The site's repository (`skraft-app.github.io`) publishes it with the site, by GitHub Actions,
at each push and every two hours: `scripts/community.py` asks Open Collective's GraphQL API once
and writes `community/community.json`, the news' pictures (`news/<slug>.jpg`, 480 pixels wide)
and the donors' (`avatars/<slug>.png`, 64 pixels) beside it. If Open Collective does not answer,
it keeps what the live site serves, the pictures too, so a deploy never takes the data away.

```json
{
  "version": 1, "collective": "https://opencollective.com/skraft",
  "news": [{ "title": "…", "date": "2026-12-18", "summary": "…", "url": "…", "image": "news/….jpg" }],
  "tiers": [{ "slug": "a-sandwich", "key": "sandwich", "type": "DONATION", "amount": 500,
              "currency": "EUR", "interval": "month", "url": "…/checkout", "donors": 7, "faces": [] }],
  "donors": [{ "name": "…", "since": "2026-12-20", "patron": false, "avatar": "avatars/….png", "url": "…" }],
  "donor_count": 2542, "month_received": { "amount": 108500, "currency": "EUR" },
  "year_received": { "amount": 1741750, "currency": "EUR" }
}
```

- **The news**: the four latest public ones; their summary as plain text (Open Collective's
  holds HTML and emoji, which the app's fonts do not draw); their first picture.
- **The tiers**: with their app key and Open Collective's type; the free gift is the gift
  without a key, else the collective's `/donate`.
- **The donors**: the patrons first — an *active* subscription to a membership, never a past
  one, though Open Collective keeps every contributor for good —, then the twelve latest
  (the box shows six). An anonymous one has an empty name; a guest account (`guest-…`) and an
  anonymous one have no profile; Open Collective's default drawing is no picture.
- **What came in** (`month_received`): the sum of the last 30 days, up to the moment the site
  asks; data without it shows the count of donors alone. `year_received`, since the 1st of
  January, is for the apps up to 0.0.24 only, which call it « cette année ».
  *Why 30 days:* a calendar year's sum falls back to 0 on the 1st of January, a calendar
  month's on every 1st, as if nobody gave any more.
- The app reads only the format versions it knows (`version`), and lets a newer one be.

## The site's page

`skraft.app/donate/` (`/fr/donate/` in French) is the box as a web page, for who does not have
the app open: the same tiers, the middle one suggested, the free gift and the donors. The home
page's pink button leads to it. It lives in the site's repository (`donate/`, `fr/donate/`,
`donate.js`, `donate.css`) and reads the same `community.json`, so an amount changed on Open
Collective reaches it by itself; without that file it keeps the amounts and links of its HTML,
and shows no donors.

**Its texts are copies** of the catalogs' `support.*`, in its HTML and `donate.js`: the site has
no build that could read the catalogs. A text of the box changed here is changed there too, and
so is a tier added, which needs its tile in both pages.

## Reading it

- **At launch, every two hours at most** (as often as the site publishes), three seconds after
  it; **when the box opens**, if the last read is ten minutes old (GitHub Pages' cache keeps the
  file as long): who just gave looks for their name there. The box shows the data kept until the
  answer comes. Off the interface's thread, through `system/http.rs`, the app's one way to the
  network (the [update check](updates.md) uses it too): `ureq` on the desktop, with the last
  `ETag` (a 304 costs nothing), the browser's `fetch` on the web (its own cache revalidates;
  GitHub Pages allows any origin).
- What was read is kept in the preferences, so a launch offline shows the last news and donors;
  data kept that cannot be read any more (a change of the site's format) is forgotten, never a
  reason to lose the other preferences. The pictures are kept in the cache folder
  (`<cache>/Skraft/community`; the browser's on the web), those no longer used taken away.
- A failure is only logged; the next launch tries again.
- **A debug build reads nothing by itself** — the guide's images must not show the day's news
  —, unless `SKRAFT_COMMUNITY_URL` names a `community.json`: `http(s)://` (the site's output of
  another collective, served locally: the site's script takes `OPENCOLLECTIVE_SLUG` and
  `COMMUNITY_TIERS`), or `file://` on the desktop (the guide's images read
  `apps/guide/community/`).

**Why through skraft.app:** Open Collective allows ten requests per address and per window
without a token, which an office or a school behind one address reaches; GitHub Pages has no
limit per address, and the users' addresses go to Skraft's site only.

## Amounts and counts

An amount is written as every amount of the app ([Properties](../model/properties.md#money)), the
system's way, in Open Collective's currency whatever the model's symbol, without cents when it
has none. Every count of a plural has its thousands apart by a narrow
no-break space (`skraft_i18n::integer`: « 2 542 donateurs »).
